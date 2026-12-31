//! `causal.rdd`: local-linear regression discontinuity, sharp
//! and fuzzy (Wald ratio). Specification:
//! `docs/literature/causal-rdd.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::causal_did::{push_summary_row, summary_table, z_p};
use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, w};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];
const RESPONSE: &str = "response";
const RUNNING: &str = "running";
const TREATMENT: &str = "treatment";

fn err_invalid(en: &str, id: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, en.to_string(), id.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kernel {
    Triangular,
    Uniform,
    Epanechnikov,
}

fn kernel_of(name: &str) -> Kernel {
    match name {
        "uniform" => Kernel::Uniform,
        "epanechnikov" => Kernel::Epanechnikov,
        _ => Kernel::Triangular,
    }
}

fn kernel_weight(kernel: Kernel, u: f64) -> f64 {
    let a = u.abs();
    match kernel {
        Kernel::Triangular => (1.0 - a).max(0.0),
        Kernel::Uniform => {
            if a <= 1.0 {
                1.0
            } else {
                0.0
            }
        }
        Kernel::Epanechnikov => (0.75 * (1.0 - u * u)).max(0.0),
    }
}

struct RddFrame {
    y: Vec<f64>,
    r: Vec<f64>,
    treat: Option<Vec<f64>>,
    n: usize,
}

fn rdd_frame(
    group: &crate::frame::Group<'_>,
    request: &MethodRequest,
    fuzzy: bool,
) -> Result<RddFrame, EngineError> {
    let mut names = vec![
        request.role(RESPONSE).first().cloned().unwrap_or_default(),
        request.role(RUNNING).first().cloned().unwrap_or_default(),
    ];
    if fuzzy {
        names.push(request.role(TREATMENT).first().cloned().unwrap_or_default());
    }
    let raw = crate::econ_ts::series(group, &names)?;
    let n = raw[0].len();
    let treat = if fuzzy {
        let t = &raw[2];
        if t.iter().any(|&v| v != 0.0 && v != 1.0) {
            return Err(err_invalid(
                "Kolom perlakuan harus berisi 0 dan 1.",
                "The treatment column must contain only 0 and 1.",
            ));
        }
        Some(t.clone())
    } else {
        None
    };
    Ok(RddFrame {
        y: raw[0].clone(),
        r: raw[1].clone(),
        treat,
        n,
    })
}

fn validate_rdd(cx: &ValidateCx<'_>, request: &MethodRequest, fuzzy: bool) -> ValidationReport {
    let mut report = crate::econ_ts::validate_unweighted(cx);
    report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
    report.merge(check_numeric(cx, request.role(RUNNING), RUNNING));
    if fuzzy {
        report.merge(check_numeric(cx, request.role(TREATMENT), TREATMENT));
    }
    report
}

/// Linearly interpolated quantile of an already sorted slice
/// (numpy default).
fn quantile(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    if n == 1 {
        return sorted[0];
    }
    let pos = q * (n - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = (lo + 1).min(n - 1);
    let frac = pos - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// Silverman rule-of-thumb bandwidth for the running variable.
fn default_bandwidth(r: &[f64]) -> Option<f64> {
    let n = r.len();
    if n < 2 {
        return None;
    }
    let mean = r.iter().sum::<f64>() / n as f64;
    let var = r.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1) as f64;
    if !var.is_finite() {
        return None;
    }
    let sd = var.sqrt();
    let mut sorted = r.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    let q1 = quantile(&sorted, 0.25);
    let q3 = quantile(&sorted, 0.75);
    let spread = sd.min((q3 - q1) / 1.349);
    let h = 0.9 * spread * libm::exp(-0.2 * libm::log(n as f64));
    if h > 0.0 && h.is_finite() {
        Some(h)
    } else {
        None
    }
}

struct JumpOut {
    jump: Option<f64>,
    psi: Vec<f64>,
    n_left: usize,
    n_right: usize,
}

/// One-sided local-linear fit; returns (intercept, influence
/// contributions) or `None` when the side is not estimable.
fn side_fit(
    idx: &[usize],
    values: &[f64],
    running: &[f64],
    cutoff: f64,
    h: f64,
    kernel: Kernel,
) -> Option<(f64, Vec<f64>)> {
    let mut s0 = 0.0;
    let mut s1 = 0.0;
    let mut s2 = 0.0;
    let mut t0 = 0.0;
    let mut t1 = 0.0;
    let mut weights: Vec<f64> = Vec::with_capacity(idx.len());
    for &i in idx {
        let u = running[i] - cutoff;
        let w = kernel_weight(kernel, u / h);
        weights.push(w);
        s0 += w;
        s1 += w * u;
        s2 += w * u * u;
        t0 += w * values[i];
        t1 += w * u * values[i];
    }
    let n_pos = weights.iter().filter(|&&w| w > 0.0).count();
    let det = s0 * s2 - s1 * s1;
    if n_pos < 2 || !matches!(det.partial_cmp(&0.0), Some(core::cmp::Ordering::Greater)) {
        return None;
    }
    let inv00 = s2 / det;
    let inv01 = -s1 / det;
    let inv11 = s0 / det;
    let b0 = inv00 * t0 + inv01 * t1;
    let b1 = inv01 * t0 + inv11 * t1;
    if !b0.is_finite() || !b1.is_finite() {
        return None;
    }
    let mut contrib = Vec::with_capacity(idx.len());
    for (k, &i) in idx.iter().enumerate() {
        let u = running[i] - cutoff;
        let e = values[i] - b0 - b1 * u;
        contrib.push(weights[k] * e * (inv00 + inv01 * u));
    }
    Some((b0, contrib))
}

/// Local-linear jump of `values` at the cutoff (right minus
/// left), with per-observation influence contributions.
fn local_jump(values: &[f64], running: &[f64], cutoff: f64, h: f64, kernel: Kernel) -> JumpOut {
    let mut psi = vec![0.0; values.len()];
    let mut intercepts: [Option<f64>; 2] = [None, None];
    let mut counts = [0usize, 0usize];
    for right in [false, true] {
        let side = usize::from(right);
        let idx: Vec<usize> = (0..values.len())
            .filter(|&i| {
                let d = running[i] - cutoff;
                let side_ok = if right { d >= 0.0 } else { d < 0.0 };
                side_ok && d.abs() <= h
            })
            .collect();
        counts[side] = idx.len();
        if let Some((b0, contrib)) = side_fit(&idx, values, running, cutoff, h, kernel) {
            intercepts[side] = Some(b0);
            let sign = if right { 1.0 } else { -1.0 };
            for (k, &i) in idx.iter().enumerate() {
                psi[i] = sign * contrib[k];
            }
        }
    }
    let jump = match (intercepts[0], intercepts[1]) {
        (Some(left), Some(right)) => Some(right - left),
        _ => None,
    };
    if jump.is_none() {
        psi.iter_mut().for_each(|p| *p = 0.0);
    }
    JumpOut {
        jump,
        psi,
        n_left: counts[0],
        n_right: counts[1],
    }
}

fn sandwich_se(psi: &[f64]) -> Option<f64> {
    let var: f64 = psi.iter().map(|p| p * p).sum();
    if var.is_finite() && var >= 0.0 {
        Some(var.sqrt())
    } else {
        None
    }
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

struct RddOptions {
    cutoff: f64,
    bandwidth: f64,
    kernel: Kernel,
}

fn read_options(request: &MethodRequest) -> Result<RddOptions, EngineError> {
    let cutoff = request.option_f64("cutoff").unwrap_or(0.0);
    let bandwidth = request.option_f64("bandwidth").unwrap_or(0.0);
    if !cutoff.is_finite() {
        return Err(err_invalid(
            "cutoff harus berhingga.",
            "cutoff must be finite.",
        ));
    }
    if bandwidth < 0.0 || !bandwidth.is_finite() {
        return Err(err_invalid(
            "bandwidth harus taknegatif dan berhingga.",
            "bandwidth must be nonnegative and finite.",
        ));
    }
    let kernel = kernel_of(request.option_str("kernel").unwrap_or("triangular"));
    Ok(RddOptions {
        cutoff,
        bandwidth,
        kernel,
    })
}

fn resolve_bandwidth(frame: &RddFrame, opt_bandwidth: f64) -> Result<f64, EngineError> {
    if opt_bandwidth > 0.0 {
        return Ok(opt_bandwidth);
    }
    default_bandwidth(&frame.r).ok_or_else(|| {
        err_invalid(
            "Bandwidth bawaan tidak dapat dihitung dari variabel berjalan.",
            "The default bandwidth cannot be computed from the running variable.",
        )
    })
}

fn push_common_summary(
    summary: &mut stat_report::TableBuilder,
    split: &[Words],
    frame: &RddFrame,
    out: &JumpOut,
    h: f64,
    cutoff: f64,
) {
    let reason = reason_absorbed();
    for (key, val) in [
        ("n", Some(frame.n as f64)),
        ("n_left", Some(out.n_left as f64)),
        ("n_right", Some(out.n_right as f64)),
        ("bandwidth", Some(h)),
        ("cutoff", Some(cutoff)),
    ] {
        push_summary_row(summary, split, key, val, &reason);
    }
}

fn ref_imbens_lemieux() -> stat_contract::Reference {
    crate::reg::reference(
        "imbens_lemieux_2008",
        "Imbens, G. W., & Lemieux, T. (2008). Regression discontinuity designs: A guide to practice. Journal of Econometrics, 142, 615.",
        "10.1016/j.jeconom.2007.05.001",
        "Regresi linear di sekitar titik potong.",
        "Local linear regression around the cutoff.",
    )
}

fn ref_hahn_todd_vdk() -> stat_contract::Reference {
    crate::reg::reference(
        "hahn_todd_van_der_klaauw_2001",
        "Hahn, J., Todd, P., & van der Klaauw, W. (2001). Identification and estimation of treatment effects with a regression-discontinuity design. Econometrica, 69, 201.",
        "10.1111/1468-0262.00183",
        "Identifikasi efek pada titik potong dan rasio Wald fuzzy.",
        "Identification of the effect at the cutoff and the fuzzy Wald ratio.",
    )
}

fn base_descriptor(mid: &str, title_id: &str, title_en: &str, fuzzy: bool) -> MethodDescriptor {
    let mut desc = MethodDescriptor::new(mid, title_id, title_en)
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(RESPONSE, "Respons", "Response").with_count(1, Some(1)))
        .with_slot(
            numeric_slot(RUNNING, "Variabel berjalan", "Running variable").with_count(1, Some(1)),
        );
    if fuzzy {
        desc = desc
            .with_slot(numeric_slot(TREATMENT, "Perlakuan", "Treatment").with_count(1, Some(1)));
    }
    desc.with_option(OptionSpec::float("cutoff", "Titik potong", "Cutoff", 0.0))
        .with_option(OptionSpec::float(
            "bandwidth",
            "Lebar pita",
            "Bandwidth",
            0.0,
        ))
        .with_option(OptionSpec::choice(
            "kernel",
            "Kernel",
            "Kernel",
            &["triangular", "uniform", "epanechnikov"],
            "triangular",
        ))
}

// ---------------------------------------------------------------------
// sharp
// ---------------------------------------------------------------------

struct SharpRdd;

impl Method for SharpRdd {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.rdd.sharp",
            "Diskontinuitas regresi (tajam)",
            "Regression discontinuity (sharp)",
            false,
        )
        .with_description(
            "Taksiran lompatan hasil pada titik potong dari regresi linear terpisah di kedua sisi titik potong.",
            "Local-linear estimate of the outcome jump at the cutoff from two-sided local regressions.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct numpy local-linear implementation on synthetic cross-section (n=400): jump 1.20911687 (SE 0.22311828) at bandwidth 0.5 with triangular kernel; point estimate recomputed with rdrobust (P-105); see docs/literature/causal-rdd.md"],
        )
        .with_reference(ref_imbens_lemieux())
        .with_reference(ref_hahn_todd_vdk())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_rdd(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let opts = read_options(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut effect_tbl = effect_table(&lead);
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = rdd_frame(group, request, false)?;
            let h = resolve_bandwidth(&frame, opts.bandwidth)?;
            let out = local_jump(&frame.y, &frame.r, opts.cutoff, h, opts.kernel);
            let se = match out.jump {
                Some(_) => sandwich_se(&out.psi),
                None => None,
            };
            push_effect_row(
                &mut effect_tbl,
                &group.split,
                "Jump at cutoff",
                out.jump,
                se,
            );
            push_common_summary(&mut summary, &group.split, &frame, &out, h, opts.cutoff);
        }
        result.push(effect_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// fuzzy
// ---------------------------------------------------------------------

struct FuzzyRdd;

impl Method for FuzzyRdd {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.rdd.fuzzy",
            "Diskontinuitas regresi (kabur)",
            "Regression discontinuity (fuzzy)",
            true,
        )
        .with_description(
            "Efek perlakuan di titik potong sebagai rasio lompatan hasil terhadap lompatan perlakuan.",
            "Local treatment effect at the cutoff as the ratio of the outcome jump to the treatment jump.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct numpy local-linear implementation on synthetic cross-section (n=400): LATE 1.65122721 (SE 0.26843619) at bandwidth 0.5 with triangular kernel; see docs/literature/causal-rdd.md"],
        )
        .with_reference(ref_hahn_todd_vdk())
        .with_reference(ref_imbens_lemieux())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_rdd(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let opts = read_options(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut effect_tbl = effect_table(&lead);
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = rdd_frame(group, request, true)?;
            let h = resolve_bandwidth(&frame, opts.bandwidth)?;
            let treat = frame.treat.clone().unwrap_or_default();
            let out_y = local_jump(&frame.y, &frame.r, opts.cutoff, h, opts.kernel);
            let out_t = local_jump(&treat, &frame.r, opts.cutoff, h, opts.kernel);
            let (tau, se) = fuzzy_ratio(&out_y, &out_t);
            push_effect_row(&mut effect_tbl, &group.split, "LATE", tau, se);
            push_common_summary(&mut summary, &group.split, &frame, &out_y, h, opts.cutoff);
            let reason = reason_absorbed();
            push_summary_row(
                &mut summary,
                &group.split,
                "jump_outcome",
                out_y.jump,
                &reason,
            );
            push_summary_row(
                &mut summary,
                &group.split,
                "jump_treatment",
                out_t.jump,
                &reason,
            );
        }
        result.push(effect_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Wald ratio of the jumps with delta-method influence-function
/// standard error.
fn fuzzy_ratio(out_y: &JumpOut, out_t: &JumpOut) -> (Option<f64>, Option<f64>) {
    let (Some(jy), Some(jt)) = (out_y.jump, out_t.jump) else {
        return (None, None);
    };
    if !jy.is_finite() || !jt.is_finite() || jt.abs() <= 1e-12 {
        return (None, None);
    }
    let tau = jy / jt;
    let psi_tau: Vec<f64> = out_y
        .psi
        .iter()
        .zip(out_t.psi.iter())
        .map(|(py, pt)| (py - tau * pt) / jt)
        .collect();
    (Some(tau), sandwich_se(&psi_tau))
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(SharpRdd);
    registry.register(FuzzyRdd);
}
