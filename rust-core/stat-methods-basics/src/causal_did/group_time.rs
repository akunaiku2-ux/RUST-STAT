//! Callaway–Sant'Anna group-time ATT and the Sun–Abraham
//! interaction-weighted estimator.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use super::{
    DidFrame, base_descriptor, did_frame, err_no_cells, fe_ols, push_summary_row, ref_sun_abraham,
    summary_table, validate_did, z_p,
};
use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{groups, result_of, split_cells, split_columns, w};

fn ref_callaway_santanna() -> stat_contract::Reference {
    crate::reg::reference(
        "callaway_santanna_2021",
        "Callaway, B., & Sant'Anna, P. H. C. (2021). Difference-in-differences with multiple time periods. Journal of Econometrics, 225, 200.",
        "10.1016/j.jeconom.2020.12.001",
        "Efek rata-rata perlakuan kelompok-waktu dan agregasinya.",
        "Group-time average treatment effects and their aggregation.",
    )
}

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
// Callaway-Sant'Anna
// ---------------------------------------------------------------------

struct CsCell {
    g: f64,
    t: f64,
    n_treated: usize,
    est: f64,
    if_vec: Vec<f64>,
}

fn cs_cells(frame: &DidFrame, not_yet: bool) -> Vec<CsCell> {
    let n_units = frame.n_units();
    let mut cells = Vec::new();
    for g in frame.cohorts() {
        let base = g - 1.0;
        if !frame.times.contains(&base) {
            continue;
        }
        for &t in &frame.times {
            if t < g {
                continue;
            }
            let treated_units: Vec<usize> = frame
                .units_of(g)
                .into_iter()
                .filter(|&u| frame.y_at(u, t).is_some() && frame.y_at(u, base).is_some())
                .collect();
            if treated_units.is_empty() {
                continue;
            }
            let control_units: Vec<usize> = (0..n_units)
                .filter(|&u| {
                    let cg = frame.cohort_of_unit[u];
                    let eligible = if not_yet {
                        cg == 0.0 || cg > t
                    } else {
                        cg == 0.0
                    };
                    eligible && frame.y_at(u, t).is_some() && frame.y_at(u, base).is_some()
                })
                .collect();
            if control_units.is_empty() {
                continue;
            }
            let delta =
                |u: usize| frame.y_at(u, t).unwrap_or(0.0) - frame.y_at(u, base).unwrap_or(0.0);
            let mu_g =
                treated_units.iter().map(|&u| delta(u)).sum::<f64>() / treated_units.len() as f64;
            let mu_c =
                control_units.iter().map(|&u| delta(u)).sum::<f64>() / control_units.len() as f64;
            let pi_g = treated_units.len() as f64 / n_units.max(1) as f64;
            let pi_c = control_units.len() as f64 / n_units.max(1) as f64;
            let mut if_vec = vec![0.0; n_units];
            for &u in &treated_units {
                if_vec[u] = (delta(u) - mu_g) / pi_g;
            }
            for &u in &control_units {
                if_vec[u] -= (delta(u) - mu_c) / pi_c;
            }
            cells.push(CsCell {
                g,
                t,
                n_treated: treated_units.len(),
                est: mu_g - mu_c,
                if_vec,
            });
        }
    }
    cells
}

struct AggRow {
    label: String,
    est: f64,
    se: f64,
}

fn combine_cells(frame: &DidFrame, cells: &[&CsCell], weights: &[f64]) -> (f64, f64) {
    let est: f64 = cells.iter().zip(weights).map(|(c, w)| w * c.est).sum();
    let n_units = frame.n_units().max(1) as f64;
    let mut total = 0.0;
    for u in 0..frame.n_units() {
        let mut s = 0.0;
        for (c, w) in cells.iter().zip(weights) {
            s += w * c.if_vec[u];
        }
        total += s * s;
    }
    (est, total.sqrt() / n_units)
}

fn cs_aggregate(frame: &DidFrame, cells: &[CsCell], kind: &str) -> Vec<AggRow> {
    match kind {
        "simple" => {
            let refs: Vec<&CsCell> = cells.iter().collect();
            let wsum: f64 = refs.iter().map(|c| c.n_treated as f64).sum();
            if wsum == 0.0 {
                return Vec::new();
            }
            let weights: Vec<f64> = refs.iter().map(|c| c.n_treated as f64 / wsum).collect();
            let (est, se) = combine_cells(frame, &refs, &weights);
            vec![AggRow {
                label: "overall".to_string(),
                est,
                se,
            }]
        }
        "group" => frame
            .cohorts()
            .iter()
            .filter_map(|&g| {
                let refs: Vec<&CsCell> = cells.iter().filter(|c| c.g == g).collect();
                let wsum: f64 = refs.iter().map(|c| c.n_treated as f64).sum();
                if refs.is_empty() || wsum == 0.0 {
                    return None;
                }
                let weights: Vec<f64> = refs.iter().map(|c| c.n_treated as f64 / wsum).collect();
                let (est, se) = combine_cells(frame, &refs, &weights);
                Some(AggRow {
                    label: format!("g={}", g as i64),
                    est,
                    se,
                })
            })
            .collect(),
        "calendar" => frame
            .times
            .iter()
            .filter_map(|&t| {
                let refs: Vec<&CsCell> = cells.iter().filter(|c| c.t == t).collect();
                let wsum: f64 = refs.iter().map(|c| c.n_treated as f64).sum();
                if refs.is_empty() || wsum == 0.0 {
                    return None;
                }
                let weights: Vec<f64> = refs.iter().map(|c| c.n_treated as f64 / wsum).collect();
                let (est, se) = combine_cells(frame, &refs, &weights);
                Some(AggRow {
                    label: format!("t={}", t as i64),
                    est,
                    se,
                })
            })
            .collect(),
        _ => {
            // dynamic (event time)
            let mut events: Vec<i64> = cells.iter().map(|c| (c.t - c.g) as i64).collect();
            events.sort_unstable();
            events.dedup();
            events
                .iter()
                .filter_map(|&e| {
                    let refs: Vec<&CsCell> =
                        cells.iter().filter(|c| (c.t - c.g) as i64 == e).collect();
                    let wsum: f64 = refs.iter().map(|c| c.n_treated as f64).sum();
                    if refs.is_empty() || wsum == 0.0 {
                        return None;
                    }
                    let weights: Vec<f64> =
                        refs.iter().map(|c| c.n_treated as f64 / wsum).collect();
                    let (est, se) = combine_cells(frame, &refs, &weights);
                    Some(AggRow {
                        label: format!("e={e}"),
                        est,
                        se,
                    })
                })
                .collect()
        }
    }
}

struct CsMethod;

impl Method for CsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.callaway_santanna",
            "ATT kelompok-waktu Callaway–Sant'Anna",
            "Callaway–Sant'Anna group-time ATT",
            false,
        )
        .with_description(
            "Efek kelompok-waktu ATT(g,t) dengan kontrol tak-pernah-dirawat dan agregasi pilihan.",
            "Group-time ATT(g,t) effects with never-treated controls and a chosen aggregation.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct formula implementation on synthetic staggered panel (48x6): ATT(4,4) 1.40687960; dynamic e=0 1.22877731 (SE 0.16361246); simple 1.43826125; see docs/literature/causal-did.md"],
        )
        .with_reference(ref_callaway_santanna())
        .with_option(OptionSpec::choice(
            "control_group",
            "Kelompok kontrol",
            "Control group",
            &["never", "not_yet"],
            "never",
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
        let not_yet = request.option_str("control_group").unwrap_or("never") == "not_yet";
        let agg_kind = request.option_str("aggregation").unwrap_or("dynamic");
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut gt_tbl = table("group_time", w("Kelompok-waktu", "Group-time"), &lead)
            .column(Column::int("cohort", w("Kohort g", "Cohort g")))
            .column(Column::int("period", w("Periode t", "Period t")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("z", w("z", "z"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        let mut agg_tbl = table("aggregate", w("Agregat", "Aggregate"), &lead)
            .column(Column::text("term", w("Istilah", "Term")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("z", w("z", "z"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, false)?;
            let cells = cs_cells(&frame, not_yet);
            if cells.is_empty() {
                return Err(err_no_cells(
                    "Tidak ada sel kelompok-waktu yang teridentifikasi (perlu kohort terawat dengan periode dasar g-1 dan kontrol yang layak).",
                    "No group-time cells are identified (a treated cohort with base period g-1 and eligible controls is required).",
                ));
            }
            let reason = reason_absorbed();
            let n_units = frame.n_units().max(1) as f64;
            for cell in &cells {
                let se = {
                    let s: f64 = cell.if_vec.iter().map(|v| v * v).sum();
                    Some(s.sqrt() / n_units)
                };
                let (z, p) = z_p(Some(cell.est), se);
                let mut row = split_cells(&group.split);
                row.push(Cell::Number(cell.g));
                row.push(Cell::Number(cell.t));
                row.push(num_cell(Some(cell.est), &reason));
                row.push(num_cell(se, &reason));
                row.push(num_cell(z, &reason));
                row.push(num_cell(p, &reason));
                gt_tbl.row(row);
            }
            for agg in cs_aggregate(&frame, &cells, agg_kind) {
                let (z, p) = z_p(Some(agg.est), Some(agg.se));
                let mut row = split_cells(&group.split);
                row.push(Cell::Words(Words::same(&agg.label)));
                row.push(num_cell(Some(agg.est), &reason));
                row.push(num_cell(Some(agg.se), &reason));
                row.push(num_cell(z, &reason));
                row.push(num_cell(p, &reason));
                agg_tbl.row(row);
            }
        }
        result.push(gt_tbl.build());
        result.push(agg_tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// Sun-Abraham
// ---------------------------------------------------------------------

struct SaCell {
    g: i64,
    e: i64,
    col: usize,
    count: usize,
}

fn sa_design(frame: &DidFrame) -> (Vec<SaCell>, Vec<Vec<f64>>) {
    let reference = if frame.has_never() {
        0.0
    } else {
        frame.cohorts().last().copied().unwrap_or(0.0)
    };
    let mut cells = Vec::new();
    let mut cols: Vec<Vec<f64>> = Vec::new();
    for &gval in &frame.cohorts() {
        if gval == reference {
            continue;
        }
        let g = gval as i64;
        let members = frame.units_of(gval);
        let mut events: Vec<i64> = Vec::new();
        for &u in &members {
            for &t in &frame.times {
                if frame.y_at(u, t).is_some() {
                    let e = t as i64 - g;
                    if e != -1 && !events.contains(&e) {
                        events.push(e);
                    }
                }
            }
        }
        events.sort_unstable();
        for e in events {
            let col: Vec<f64> = (0..frame.n)
                .map(|r| {
                    if frame.cohort_of_unit[frame.unit_idx[r]] == gval
                        && frame.times[frame.time_idx[r]] as i64 - g == e
                    {
                        1.0
                    } else {
                        0.0
                    }
                })
                .collect();
            let count = col.iter().filter(|&&v| v == 1.0).count();
            if count > 0 {
                cells.push(SaCell {
                    g,
                    e,
                    col: cols.len(),
                    count,
                });
                cols.push(col);
            }
        }
    }
    (cells, cols)
}

struct SaMethod;

impl Method for SaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.sun_abraham",
            "Penaksir tertimbang interaksi Sun–Abraham",
            "Sun–Abraham interaction-weighted estimator",
            false,
        )
        .with_description(
            "Regresi jenuh kohort kali periode-relatif dengan agregasi bobot pangsa kohort.",
            "Saturated cohort-by-relative-period regression aggregated with cohort-share weights.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct saturated dummy-OLS/numpy on synthetic staggered panel (48x6): CATT(4,0) 1.40687960 (SE 0.41010919); dynamic e=0 1.22877731 (SE 0.19332733); see docs/literature/causal-did.md"],
        )
        .with_reference(ref_sun_abraham())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut ce_tbl = table("cohort_effects", w("Efek kohort", "Cohort effects"), &lead)
            .column(Column::int("cohort", w("Kohort g", "Cohort g")))
            .column(Column::int(
                "rel_period",
                w("Periode relatif", "Relative period"),
            ))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("t", w("t", "t"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        let mut dyn_tbl = table("dynamic", w("Dinamis", "Dynamic"), &lead)
            .column(Column::int(
                "rel_period",
                w("Periode relatif", "Relative period"),
            ))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("t", w("t", "t"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, false)?;
            let (cells, cols) = sa_design(&frame);
            if cells.is_empty() {
                return Err(err_no_cells(
                    "Tidak ada sel kohort-periode yang teridentifikasi.",
                    "No cohort-by-period cells are identified.",
                ));
            }
            let fit = fe_ols(&frame, &cols);
            let reason = reason_absorbed();
            let (df_resid, get_beta, get_se) = match &fit {
                Some(f) => (
                    f.df_resid,
                    f.beta.clone(),
                    (0..cols.len()).map(|j| f.se_of(j)).collect::<Vec<_>>(),
                ),
                None => (0, vec![None; cols.len()], vec![None; cols.len()]),
            };
            for cell in &cells {
                let est = get_beta[cell.col];
                let se = get_se[cell.col];
                let (t, p) = super::t_p(est, se, df_resid);
                let mut row = split_cells(&group.split);
                row.push(Cell::Number(cell.g as f64));
                row.push(Cell::Number(cell.e as f64));
                row.push(num_cell(est, &reason));
                row.push(num_cell(se, &reason));
                row.push(num_cell(t, &reason));
                row.push(num_cell(p, &reason));
                ce_tbl.row(row);
            }
            // Dynamic aggregation for e >= 0.
            let mut events: Vec<i64> = cells.iter().filter(|c| c.e >= 0).map(|c| c.e).collect();
            events.sort_unstable();
            events.dedup();
            for e in events {
                let members: Vec<&SaCell> = cells.iter().filter(|c| c.e == e).collect();
                let wsum: f64 = members.iter().map(|c| c.count as f64).sum();
                let (est, se) = match (&fit, wsum) {
                    (Some(f), w) if w > 0.0 && members.iter().all(|c| f.beta[c.col].is_some()) => {
                        let weights: Vec<f64> =
                            members.iter().map(|c| c.count as f64 / w).collect();
                        let mut est = 0.0;
                        let mut var = 0.0;
                        for (a, ca) in members.iter().enumerate() {
                            est += weights[a] * f.beta[ca.col].unwrap_or(0.0);
                            for (b, cb) in members.iter().enumerate() {
                                var += weights[a] * f.cov[(ca.col, cb.col)] * weights[b];
                            }
                        }
                        let se = if var > 0.0 && var.is_finite() {
                            Some(var.sqrt())
                        } else {
                            None
                        };
                        (Some(est), se)
                    }
                    _ => (None, None),
                };
                let (t, p) = super::t_p(est, se, df_resid);
                let mut row = split_cells(&group.split);
                row.push(Cell::Number(e as f64));
                row.push(num_cell(est, &reason));
                row.push(num_cell(se, &reason));
                row.push(num_cell(t, &reason));
                row.push(num_cell(p, &reason));
                dyn_tbl.row(row);
            }
            for (key, val) in [
                ("n", frame.n as f64),
                ("units", frame.n_units() as f64),
                ("periods", frame.n_times() as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason);
            }
        }
        result.push(ce_tbl.build());
        result.push(dyn_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Registers the group-time methods of C-125.
pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(CsMethod);
    registry.register(SaMethod);
}
