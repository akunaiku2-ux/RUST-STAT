//! `causal.sdid.synthetic_did`: synthetic difference-in-differences
//! (Arkhangelsky et al. 2021), applied cohort by cohort against the
//! never-treated pool. Specification:
//! `docs/literature/causal-sdid.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_report::{Cell, Column, Words};

use crate::causal_did::{
    DidFrame, base_descriptor, did_frame, err_no_cells, push_summary_row, summary_table,
    validate_did, z_p,
};
use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{groups, result_of, split_cells, split_columns, w};

/// Euclidean projection onto the probability simplex.
fn proj_simplex(v: &[f64]) -> Vec<f64> {
    let n = v.len();
    if n == 0 {
        return Vec::new();
    }
    let mut sorted: Vec<f64> = v.to_vec();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap_or(core::cmp::Ordering::Equal));
    let mut cum = 0.0;
    let mut rho = 0usize;
    let mut theta = 0.0;
    for (j, &u) in sorted.iter().enumerate() {
        cum += u;
        let t = (cum - 1.0) / (j + 1) as f64;
        if u - t > 0.0 {
            rho = j;
            theta = t;
        }
    }
    let _ = rho;
    v.iter().map(|&x| (x - theta).max(0.0)).collect()
}

/// Ridge-regularised simplex QP:
/// `min ||A w - b||^2 + ridge ||w||^2` over the simplex, by FISTA
/// with a power-iteration Lipschitz constant. Deterministic.
fn simplex_qp(a: &Matrix, b: &[f64], ridge: f64) -> Vec<f64> {
    let (m, n) = (a.rows(), a.columns());
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![1.0];
    }
    let ata_times = |x: &[f64]| -> Vec<f64> {
        let ax: Vec<f64> = (0..m)
            .map(|i| (0..n).map(|j| a[(i, j)] * x[j]).sum())
            .collect();
        (0..n)
            .map(|j| (0..m).map(|i| a[(i, j)] * ax[i]).sum::<f64>() + ridge * x[j])
            .collect()
    };
    // Power iteration for lambda_max(A'A + ridge I).
    let mut v: Vec<f64> = (0..n).map(|j| libm::sin(1.7 * (j as f64 + 1.0)) + 0.3).collect();
    let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-300);
    v.iter_mut().for_each(|x| *x /= norm);
    let mut lambda = 0.0;
    for _ in 0..300 {
        let w = ata_times(&v);
        lambda = w.iter().zip(&v).map(|(x, y)| x * y).sum();
        let norm = w.iter().map(|x| x * x).sum::<f64>().sqrt();
        if !(norm > 0.0) || !norm.is_finite() {
            break;
        }
        v = w.iter().map(|x| x / norm).collect();
    }
    let lipschitz = (2.0 * lambda).max(1e-12);
    let grad = |x: &[f64]| -> Vec<f64> {
        let ax: Vec<f64> = (0..m)
            .map(|i| (0..n).map(|j| a[(i, j)] * x[j]).sum::<f64>() - b[i])
            .collect();
        (0..n)
            .map(|j| {
                2.0 * (0..m).map(|i| a[(i, j)] * ax[i]).sum::<f64>() + 2.0 * ridge * x[j]
            })
            .collect()
    };
    let mut x = vec![1.0 / n as f64; n];
    let mut y = x.clone();
    let mut t: f64 = 1.0;
    for _ in 0..8000 {
        let g = grad(&y);
        let stepped: Vec<f64> = y
            .iter()
            .zip(&g)
            .map(|(&yi, &gi)| yi - gi / lipschitz)
            .collect();
        let x_new = proj_simplex(&stepped);
        let t_new = 0.5 * (1.0 + (1.0 + 4.0 * t * t).sqrt());
        let mom = (t - 1.0) / t_new;
        y = x_new
            .iter()
            .zip(&x)
            .map(|(&xn, &xo)| xn + mom * (xn - xo))
            .collect();
        x = x_new;
        t = t_new;
    }
    let sum: f64 = x.iter().sum();
    if sum > 0.0 {
        x.iter_mut().for_each(|v| *v /= sum);
    }
    x
}

struct CohortFit {
    g: f64,
    tau: f64,
    psi: Vec<f64>,
    n_treated: usize,
    t_post: usize,
}

fn cohort_sdid(frame: &DidFrame, g: f64, controls: &[usize]) -> Option<CohortFit> {
    let pre: Vec<f64> = frame.times.iter().copied().filter(|&t| t < g).collect();
    let post: Vec<f64> = frame.times.iter().copied().filter(|&t| t >= g).collect();
    if pre.len() < 2 || post.is_empty() || controls.is_empty() {
        return None;
    }
    let complete = |u: usize| frame.times.iter().all(|&t| frame.y_at(u, t).is_some());
    let treated: Vec<usize> = frame
        .units_of(g)
        .into_iter()
        .filter(|&u| complete(u))
        .collect();
    let controls: Vec<usize> = controls
        .iter()
        .copied()
        .filter(|&u| complete(u))
        .collect();
    if treated.is_empty() || controls.is_empty() {
        return None;
    }
    let y = |u: usize, t: f64| frame.y_at(u, t).unwrap_or(0.0);
    let n_tr = treated.len();
    // sigma2 from treated first differences over pre-periods.
    let mut diffs = Vec::new();
    for &u in &treated {
        for w in pre.windows(2) {
            diffs.push(y(u, w[1]) - y(u, w[0]));
        }
    }
    if diffs.is_empty() {
        return None;
    }
    let sigma2: f64 = diffs.iter().map(|d| d * d).sum::<f64>() / diffs.len() as f64;
    let zeta2 = (n_tr as f64 * post.len() as f64).sqrt() * sigma2;
    // Unit weights.
    let a_unit = Matrix::from_fn(pre.len(), controls.len(), |i, j| {
        y(controls[j], pre[i])
    });
    let b_unit: Vec<f64> = pre
        .iter()
        .map(|&t| treated.iter().map(|&u| y(u, t)).sum::<f64>() / n_tr as f64)
        .collect();
    let omega = simplex_qp(&a_unit, &b_unit, zeta2);
    // Time weights.
    let a_time = Matrix::from_fn(controls.len(), pre.len(), |i, j| {
        omega[i].sqrt() * y(controls[i], pre[j])
    });
    let b_time: Vec<f64> = controls
        .iter()
        .enumerate()
        .map(|(i, &u)| {
            omega[i].sqrt()
                * post.iter().map(|&t| y(u, t)).sum::<f64>()
                / post.len() as f64
        })
        .collect();
    let lambda = simplex_qp(&a_time, &b_time, zeta2);
    // u_i values and tau.
    let tilde = |t: f64| -> f64 {
        if t < g {
            match pre.iter().position(|&p| p == t) {
                Some(pos) => -lambda[pos],
                None => 0.0,
            }
        } else {
            1.0 / post.len() as f64
        }
    };
    let u_of = |u: usize| frame.times.iter().map(|&t| tilde(t) * y(u, t)).sum::<f64>();
    let u_tr: Vec<f64> = treated.iter().map(|&u| u_of(u)).collect();
    let u_co: Vec<f64> = controls.iter().map(|&u| u_of(u)).collect();
    let mean_tr: f64 = u_tr.iter().sum::<f64>() / n_tr as f64;
    let mean_co: f64 = controls
        .iter()
        .zip(&omega)
        .zip(&u_co)
        .map(|((_, o), v)| (*o) * (*v))
        .sum();
    let tau = mean_tr - mean_co;
    let n_all = frame.n_units().max(1) as f64;
    let mut psi = vec![0.0; frame.n_units()];
    for (k, &u) in treated.iter().enumerate() {
        psi[u] = (u_tr[k] - mean_tr) * n_all / n_tr as f64;
    }
    for (k, &u) in controls.iter().enumerate() {
        psi[u] = -omega[k] * (u_co[k] - mean_co) * n_all;
    }
    Some(CohortFit {
        g,
        tau,
        psi,
        n_treated: n_tr,
        t_post: post.len(),
    })
}

fn num_cell(v: Option<f64>, reason: &Words) -> Cell {
    match v {
        Some(x) if x.is_finite() => Cell::Number(x),
        _ => Cell::Undefined(reason.clone()),
    }
}

struct SdidMethod;

impl Method for SdidMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.sdid.synthetic_did",
            "Synthetic DiD",
            "Synthetic difference-in-differences",
            false,
        )
        .with_description(
            "Synthetic difference-in-differences with ridge-regularised simplex unit and time weights, estimated cohort by cohort against never-treated units.",
            "Synthetic difference-in-differences with ridge-regularised simplex unit and time weights, estimated cohort by cohort against never-treated units.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct scipy SLSQP implementation of the documented weight problems on synthetic staggered panel (48x6): overall 1.55146146 (SE 0.15413301); tau(4) 1.77544397; see docs/literature/causal-sdid.md"],
        )
        .with_reference(crate::reg::reference(
            "arkhangelsky_et_al_2021",
            "Arkhangelsky, D., Athey, S., Hirshberg, D. A., Imbens, G. W., & Wager, S. (2021). Synthetic difference-in-differences. American Economic Review, 111, 4088.",
            "10.1257/aer.20190159",
            "Penaksir synthetic difference-in-differences.",
            "The synthetic difference-in-differences estimator.",
        ))
        .with_option(OptionSpec::choice(
            "aggregation",
            "Agregasi",
            "Aggregation",
            &["simple", "group"],
            "simple",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let agg_kind = request.option_str("aggregation").unwrap_or("simple");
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
            let controls_all = frame.units_of(0.0);
            let fits: Vec<CohortFit> = frame
                .cohorts()
                .iter()
                .filter_map(|&g| cohort_sdid(&frame, g, &controls_all))
                .collect();
            if fits.is_empty() {
                return Err(err_no_cells(
                    "Tidak ada kohort yang dapat ditaksir dengan synthetic DiD (perlu unit tak pernah dirawat lengkap dan sekurang-kurangnya dua periode pra).",
                    "No cohort can be estimated by synthetic DiD (complete never-treated units and at least two pre-periods are required).",
                ));
            }
            let reason = reason_absorbed();
            let n_all = frame.n_units().max(1) as f64;
            let push_row = |tbl: &mut stat_report::TableBuilder, label: &str, est: f64, se: f64| {
                let (z, p) = z_p(Some(est), Some(se));
                let mut row = split_cells(&group.split);
                row.push(Cell::Words(Words::same(label)));
                row.push(num_cell(Some(est), &reason));
                row.push(num_cell(Some(se), &reason));
                row.push(num_cell(z, &reason));
                row.push(num_cell(p, &reason));
                tbl.row(row);
            };
            if agg_kind == "group" {
                for fit in &fits {
                    let var: f64 = fit.psi.iter().map(|v| v * v).sum::<f64>() / (n_all * n_all);
                    push_row(
                        &mut agg_tbl,
                        &format!("g={}", fit.g as i64),
                        fit.tau,
                        var.sqrt(),
                    );
                }
            } else {
                let wsum: f64 = fits
                    .iter()
                    .map(|f| (f.n_treated * f.t_post) as f64)
                    .sum();
                let est: f64 = fits
                    .iter()
                    .map(|f| (f.n_treated * f.t_post) as f64 * f.tau)
                    .sum::<f64>()
                    / wsum;
                let mut psi = vec![0.0; frame.n_units()];
                for fit in &fits {
                    let w = (fit.n_treated * fit.t_post) as f64 / wsum;
                    for (i, v) in psi.iter_mut().enumerate() {
                        *v += w * fit.psi[i];
                    }
                }
                let var: f64 = psi.iter().map(|v| v * v).sum::<f64>() / (n_all * n_all);
                push_row(&mut agg_tbl, "overall", est, var.sqrt());
            }
            for (key, val) in [
                ("n", frame.n as f64),
                ("units", frame.n_units() as f64),
                ("periods", frame.n_times() as f64),
                ("never_treated_units", controls_all.len() as f64),
                ("cohorts_estimated", fits.len() as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason);
            }
        }
        result.push(agg_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Registers the SDID method of C-126.
pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(SdidMethod);
}
