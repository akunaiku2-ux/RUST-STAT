//! `sem.cb`: covariance-based structural equation modelling —
//! maximum-likelihood estimation of reflective factor models
//! (`cbsem_ml`), the same with Satorra-Bentler robust scaling
//! (`cbsem_mlm`), and a full fit-index report
//! (`fit_indices_report`). The model (constructs, indicators,
//! paths) comes from `MethodRequest::model`; only reflective
//! measurement without higher-order constructs or moderations
//! is estimable. Specification: `docs/literature/sem-cb.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Reference, ValidationReport,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous, NoncentralChiSquared};
use stat_report::Column;

use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{groups, result_of, split_cells, split_columns, w};
use crate::sem_pls::engine::OuterMode;
use crate::sem_pls::{
    SemSpec, descriptor, err_model, num_cell, parse_spec, preds_of, read_blocks, txt_cell,
    validate_sem,
};

type Mat = Vec<Vec<f64>>;

fn zeros(rows: usize, cols: usize) -> Mat {
    vec![vec![0.0; cols]; rows]
}

fn ident(n: usize) -> Mat {
    let mut m = zeros(n, n);
    for i in 0..n {
        m[i][i] = 1.0;
    }
    m
}

fn transpose(a: &Mat) -> Mat {
    let rows = a.len();
    let cols = a.first().map_or(0, Vec::len);
    let mut out = zeros(cols, rows);
    for i in 0..rows {
        for j in 0..cols {
            out[j][i] = a[i][j];
        }
    }
    out
}

fn mul(a: &Mat, b: &Mat) -> Mat {
    let rows = a.len();
    let inner = b.len();
    let cols = b.first().map_or(0, Vec::len);
    let mut out = zeros(rows, cols);
    for i in 0..rows {
        for k in 0..inner {
            let aik = a[i][k];
            if aik != 0.0 {
                for j in 0..cols {
                    out[i][j] += aik * b[k][j];
                }
            }
        }
    }
    out
}

/// Gauss-Jordan inverse with partial pivoting; `None` when a
/// pivot vanishes.
fn mat_inv(a: &Mat) -> Option<Mat> {
    let n = a.len();
    let mut aug: Vec<Vec<f64>> = Vec::with_capacity(n);
    for i in 0..n {
        let mut row = a[i].clone();
        row.resize(2 * n, 0.0);
        row[n + i] = 1.0;
        aug.push(row);
    }
    for col in 0..n {
        let mut piv = col;
        let mut best = aug[col][col].abs();
        for r in (col + 1)..n {
            let v = aug[r][col].abs();
            if v > best {
                best = v;
                piv = r;
            }
        }
        if !matches!(
            best.partial_cmp(&1e-13),
            Some(core::cmp::Ordering::Greater)
        ) {
            return None;
        }
        if piv != col {
            aug.swap(col, piv);
        }
        let d = aug[col][col];
        for v in aug[col].iter_mut() {
            *v /= d;
        }
        for r in 0..n {
            if r != col {
                let f = aug[r][col];
                if f != 0.0 {
                    let prow = aug[col].clone();
                    for c in 0..(2 * n) {
                        aug[r][c] -= f * prow[c];
                    }
                }
            }
        }
    }
    Some(
        aug.iter()
            .map(|row| row[n..].to_vec())
            .collect::<Mat>(),
    )
}

/// log|det| by LU with partial pivoting; `None` when singular or
/// the determinant is not positive (the model matrix must be PD).
fn logdet_pd(a: &Mat) -> Option<f64> {
    let n = a.len();
    let mut m = a.clone();
    let mut sign = 1.0f64;
    let mut logdet = 0.0;
    for col in 0..n {
        let mut piv = col;
        let mut best = m[col][col].abs();
        for r in (col + 1)..n {
            let v = m[r][col].abs();
            if v > best {
                best = v;
                piv = r;
            }
        }
        if !matches!(
            best.partial_cmp(&1e-300),
            Some(core::cmp::Ordering::Greater)
        ) {
            return None;
        }
        if piv != col {
            m.swap(col, piv);
            sign = -sign;
        }
        let d = m[col][col];
        if d < 0.0 {
            sign = -sign;
        }
        logdet += libm::log(d.abs());
        for r in (col + 1)..n {
            let f = m[r][col] / d;
            if f != 0.0 {
                for c in col..n {
                    let v = m[col][c];
                    m[r][c] -= f * v;
                }
            }
        }
    }
    if sign > 0.0 {
        Some(logdet)
    } else {
        None
    }
}

fn trace(a: &Mat) -> f64 {
    a.iter().enumerate().map(|(i, row)| row[i]).sum()
}

// ---------------------------------------------------------------------
// Model and parameterization
// ---------------------------------------------------------------------

struct CbModel {
    counts: Vec<usize>,
    starts: Vec<usize>,
    exog: Vec<usize>,
    paths: Vec<(usize, usize)>,
    p: usize,
    jcount: usize,
}

struct Layout {
    load: Vec<Vec<Option<usize>>>,
    logpsi: Vec<Vec<usize>>,
    exog_var: Vec<usize>,
    exog_cov: Vec<((usize, usize), usize)>,
    dist: Vec<Option<usize>>,
    path: Vec<usize>,
    t: usize,
}

fn build_model(spec: &SemSpec) -> Result<(CbModel, Layout), EngineError> {
    if spec.modes.iter().any(|m| *m != OuterMode::A) {
        return Err(err_model(
            "CB-SEM memerlukan pengukuran reflektif untuk semua konstruk.",
            "CB-SEM requires reflective measurement for every construct.",
        ));
    }
    if spec.higher_order.iter().any(Option::is_some) {
        return Err(err_model(
            "CB-SEM tidak mendukung konstruk tingkat tinggi.",
            "CB-SEM does not support higher-order constructs.",
        ));
    }
    if !spec.moderations.is_empty() {
        return Err(err_model(
            "CB-SEM tidak mendukung moderasi.",
            "CB-SEM does not support moderations.",
        ));
    }
    let jcount = spec.ids.len();
    let counts: Vec<usize> = spec.ind_names.iter().map(Vec::len).collect();
    let mut starts = Vec::with_capacity(jcount);
    let mut acc = 0usize;
    for &c in &counts {
        starts.push(acc);
        acc += c;
    }
    let preds = preds_of(&spec.paths, jcount);
    let exog: Vec<usize> = (0..jcount).filter(|&j| preds[j].is_empty()).collect();
    let mut t = 0usize;
    let mut load: Vec<Vec<Option<usize>>> = Vec::with_capacity(jcount);
    for &c in &counts {
        let mut row: Vec<Option<usize>> = Vec::with_capacity(c);
        for k in 0..c {
            if k == 0 {
                row.push(None);
            } else {
                row.push(Some(t));
                t += 1;
            }
        }
        load.push(row);
    }
    let mut logpsi: Vec<Vec<usize>> = Vec::with_capacity(jcount);
    for &c in &counts {
        let mut row = Vec::with_capacity(c);
        for _ in 0..c {
            row.push(t);
            t += 1;
        }
        logpsi.push(row);
    }
    let mut exog_var = Vec::with_capacity(exog.len());
    for _ in &exog {
        exog_var.push(t);
        t += 1;
    }
    let mut exog_cov = Vec::new();
    for a in 0..exog.len() {
        for b in (a + 1)..exog.len() {
            exog_cov.push(((exog[a], exog[b]), t));
            t += 1;
        }
    }
    let mut dist: Vec<Option<usize>> = Vec::with_capacity(jcount);
    for j in 0..jcount {
        if preds[j].is_empty() {
            dist.push(None);
        } else {
            dist.push(Some(t));
            t += 1;
        }
    }
    let mut path = Vec::with_capacity(spec.paths.len());
    for _ in &spec.paths {
        path.push(t);
        t += 1;
    }
    let model = CbModel {
        counts,
        starts,
        exog,
        paths: spec.paths.clone(),
        p: acc,
        jcount,
    };
    let layout = Layout {
        load,
        logpsi,
        exog_var,
        exog_cov,
        dist,
        path,
        t,
    };
    Ok((model, layout))
}

/// Model-implied covariance Sigma(theta); `None` when (I - B) is
/// singular.
fn sigma(model: &CbModel, layout: &Layout, theta: &[f64]) -> Option<Mat> {
    let (p, jcount) = (model.p, model.jcount);
    let mut lam = zeros(p, jcount);
    let mut psi = vec![0.0; p];
    for j in 0..jcount {
        for k in 0..model.counts[j] {
            let row = model.starts[j] + k;
            lam[row][j] = match layout.load[j][k] {
                Some(idx) => theta[idx],
                None => 1.0,
            };
            psi[row] = libm::exp(theta[layout.logpsi[j][k]]);
        }
    }
    let mut psi_lat = zeros(jcount, jcount);
    for (e, &j) in model.exog.iter().enumerate() {
        psi_lat[j][j] = libm::exp(theta[layout.exog_var[e]]);
    }
    for &((a, b), idx) in &layout.exog_cov {
        psi_lat[a][b] = theta[idx];
        psi_lat[b][a] = theta[idx];
    }
    for j in 0..jcount {
        if let Some(idx) = layout.dist[j] {
            psi_lat[j][j] = libm::exp(theta[idx]);
        }
    }
    let mut ib = ident(jcount);
    for (pi, &(f, t)) in model.paths.iter().enumerate() {
        ib[t][f] -= theta[layout.path[pi]];
    }
    let ib_inv = mat_inv(&ib)?;
    let phi = mul(&mul(&ib_inv, &psi_lat), &transpose(&ib_inv));
    let mut sig = mul(&mul(&lam, &phi), &transpose(&lam));
    for i in 0..p {
        sig[i][i] += psi[i];
    }
    Some(sig)
}

fn f_ml(
    model: &CbModel,
    layout: &Layout,
    theta: &[f64],
    s: &Mat,
    logdet_s: f64,
) -> f64 {
    let Some(sig) = sigma(model, layout, theta) else {
        return 1e10;
    };
    let Some(ld) = logdet_pd(&sig) else {
        return 1e10;
    };
    let Some(sig_inv) = mat_inv(&sig) else {
        return 1e10;
    };
    ld + trace(&mul(s, &sig_inv)) - logdet_s - model.p as f64
}

fn start_theta(layout: &Layout) -> Vec<f64> {
    let mut theta = vec![0.3; layout.t];
    for row in &layout.load {
        for cell in row {
            if let Some(idx) = cell {
                theta[*idx] = 0.8;
            }
        }
    }
    for row in &layout.logpsi {
        for &idx in row {
            theta[idx] = libm::log(0.36);
        }
    }
    for &idx in &layout.exog_var {
        theta[idx] = 0.0;
    }
    for &(_, idx) in &layout.exog_cov {
        theta[idx] = 0.0;
    }
    for cell in &layout.dist {
        if let Some(idx) = cell {
            theta[*idx] = libm::log(0.5);
        }
    }
    theta
}

// ---------------------------------------------------------------------
// BFGS optimizer (central-difference gradients, Armijo backtracking)
// ---------------------------------------------------------------------

fn grad_central(f: &dyn Fn(&[f64]) -> f64, x: &[f64]) -> Vec<f64> {
    let h = 1e-6;
    x.iter()
        .enumerate()
        .map(|(i, &xi)| {
            let mut xp = x.to_vec();
            xp[i] = xi + h;
            let mut xm = x.to_vec();
            xm[i] = xi - h;
            (f(&xp) - f(&xm)) / (2.0 * h)
        })
        .collect()
}

fn bfgs_once(f: &dyn Fn(&[f64]) -> f64, x0: &[f64]) -> Vec<f64> {
    let n = x0.len();
    let mut x = x0.to_vec();
    let mut fx = f(&x);
    let mut g = grad_central(f, &x);
    let mut inv_h = ident(n);
    for _ in 0..500 {
        if g.iter().all(|v| v.abs() < 1e-8) {
            break;
        }
        let mut p: Vec<f64> = inv_h
            .iter()
            .map(|row| -row.iter().zip(g.iter()).map(|(a, b)| a * b).sum::<f64>())
            .collect();
        let mut gp: f64 = g.iter().zip(p.iter()).map(|(a, b)| a * b).sum();
        if !(gp < 0.0) {
            inv_h = ident(n);
            p = g.iter().map(|v| -v).collect();
            gp = -g.iter().map(|v| v * v).sum::<f64>();
        }
        let mut alpha = 1.0;
        let mut accepted: Option<(Vec<f64>, f64)> = None;
        for _ in 0..80 {
            let xn: Vec<f64> = x
                .iter()
                .zip(p.iter())
                .map(|(a, b)| a + alpha * b)
                .collect();
            let fn_ = f(&xn);
            if fn_ <= fx + 1e-4 * alpha * gp {
                accepted = Some((xn, fn_));
                break;
            }
            alpha *= 0.5;
        }
        let Some((xn, fn_)) = accepted else {
            break;
        };
        let gn = grad_central(f, &xn);
        let s: Vec<f64> = xn.iter().zip(x.iter()).map(|(a, b)| a - b).collect();
        let y: Vec<f64> = gn.iter().zip(g.iter()).map(|(a, b)| a - b).collect();
        let sy: f64 = s.iter().zip(y.iter()).map(|(a, b)| a * b).sum();
        if sy > 1e-12 {
            let hy: Vec<f64> = inv_h
                .iter()
                .map(|row| row.iter().zip(y.iter()).map(|(a, b)| a * b).sum::<f64>())
                .collect();
            let yhy: f64 = y.iter().zip(hy.iter()).map(|(a, b)| a * b).sum();
            let rho = 1.0 / sy;
            let tau = 1.0 + rho * yhy;
            let mut next = inv_h.clone();
            for i in 0..n {
                for j in 0..n {
                    next[i][j] += rho * (tau * s[i] * s[j] - hy[i] * s[j] - s[i] * hy[j]);
                }
            }
            inv_h = next;
        }
        x = xn;
        fx = fn_;
        g = gn;
    }
    x
}

fn bfgs(f: &dyn Fn(&[f64]) -> f64, x0: &[f64]) -> Vec<f64> {
    let once = bfgs_once(f, x0);
    bfgs_once(f, &once)
}

/// Parameter covariance (2/(n-1)) * H^-1 from the central-difference
/// Hessian (h = 1e-5) of the ML discrepancy.
fn param_cov(f: &dyn Fn(&[f64]) -> f64, x: &[f64], n_obs: usize) -> Option<Mat> {
    let t = x.len();
    let h = 1e-5;
    let f0 = f(x);
    let mut fp = vec![0.0; t];
    let mut fm = vec![0.0; t];
    let mut hess = zeros(t, t);
    for i in 0..t {
        let mut xp = x.to_vec();
        xp[i] += h;
        let mut xm = x.to_vec();
        xm[i] -= h;
        fp[i] = f(&xp);
        fm[i] = f(&xm);
        hess[i][i] = (fp[i] - 2.0 * f0 + fm[i]) / (h * h);
    }
    for i in 0..t {
        for j in (i + 1)..t {
            let mut xpp = x.to_vec();
            xpp[i] += h;
            xpp[j] += h;
            let mut xpm = x.to_vec();
            xpm[i] += h;
            xpm[j] -= h;
            let mut xmp = x.to_vec();
            xmp[i] -= h;
            xmp[j] += h;
            let mut xmm = x.to_vec();
            xmm[i] -= h;
            xmm[j] -= h;
            let v = (f(&xpp) - f(&xpm) - f(&xmp) + f(&xmm)) / (4.0 * h * h);
            hess[i][j] = v;
            hess[j][i] = v;
        }
    }
    let inv = mat_inv(&hess)?;
    let scale = 2.0 / (n_obs - 1) as f64;
    Some(
        inv.iter()
            .map(|row| row.iter().map(|v| v * scale).collect())
            .collect(),
    )
}

// ---------------------------------------------------------------------
// Fit indices
// ---------------------------------------------------------------------

struct FitIx {
    chisq: f64,
    df: usize,
    p_value: Option<f64>,
    cmin_df: Option<f64>,
    cfi: Option<f64>,
    tli: Option<f64>,
    rmsea: Option<f64>,
    rmsea_lo: Option<f64>,
    rmsea_hi: Option<f64>,
    srmr: Option<f64>,
    gfi: Option<f64>,
    agfi: Option<f64>,
    nfi: Option<f64>,
    rfi: Option<f64>,
    ifi: Option<f64>,
}

fn ncx2_cdf(x: f64, df: usize, lam: f64) -> f64 {
    match NoncentralChiSquared::new(df as f64, lam) {
        Ok(d) => d.tails(x).lower,
        Err(_) => f64::NAN,
    }
}

fn rmsea_ci(chisq: f64, df: usize, n_obs: usize) -> (f64, f64) {
    let find_lam = |prob: f64| -> f64 {
        let mut lo = 0.0;
        let mut hi = 1.0;
        while ncx2_cdf(chisq, df, hi) > prob && hi < 1e12 {
            hi *= 2.0;
        }
        for _ in 0..90 {
            let mid = 0.5 * (lo + hi);
            if ncx2_cdf(chisq, df, mid) > prob {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };
    let denom = df as f64 * (n_obs - 1) as f64;
    let lo = (find_lam(0.95) / denom).max(0.0).sqrt();
    let hi = (find_lam(0.05) / denom).max(0.0).sqrt();
    (lo, hi)
}

fn fit_indices(
    chisq: f64,
    df: usize,
    chisq_b: f64,
    df_b: usize,
    s: &Mat,
    sig: &Mat,
    n_obs: usize,
    with_ci: bool,
) -> FitIx {
    let p = s.len();
    let q = p * (p + 1) / 2;
    let p_value = ChiSquared::new(df as f64)
        .map_or(None, |d| Some(d.tails(chisq).upper));
    let cmin_df = if df > 0 {
        Some(chisq / df as f64)
    } else {
        None
    };
    let num = (chisq - df as f64).max(0.0);
    let den_b = (chisq_b - df_b as f64).max(num).max(0.0);
    let cfi = if den_b > 0.0 {
        Some(1.0 - num / den_b)
    } else {
        Some(1.0)
    };
    let tli = if df > 0 && df_b > 0 && chisq_b > 0.0 {
        let rb = chisq_b / df_b as f64;
        if (rb - 1.0).abs() > 0.0 {
            Some((rb - chisq / df as f64) / (rb - 1.0))
        } else {
            None
        }
    } else {
        None
    };
    let rmsea = if df > 0 {
        Some((num / (df as f64 * (n_obs - 1) as f64)).sqrt())
    } else {
        None
    };
    let (rmsea_lo, rmsea_hi) = if with_ci && df > 0 {
        let (lo, hi) = rmsea_ci(chisq, df, n_obs);
        (Some(lo), Some(hi))
    } else {
        (None, None)
    };
    let nfi = if chisq_b > 0.0 {
        Some((chisq_b - chisq) / chisq_b)
    } else {
        None
    };
    let ifi = if chisq_b - df as f64 > 0.0 {
        Some((chisq_b - chisq) / (chisq_b - df as f64))
    } else {
        None
    };
    let rfi = if df > 0 && df_b > 0 && chisq_b > 0.0 {
        Some(1.0 - (chisq / df as f64) / (chisq_b / df_b as f64))
    } else {
        None
    };
    let mut ss = 0.0;
    for j in 0..p {
        for i in 0..=j {
            let denom = (s[i][i] * s[j][j]).sqrt();
            if denom > 0.0 {
                let r = (s[i][j] - sig[i][j]) / denom;
                ss += r * r;
            }
        }
    }
    let srmr = Some((2.0 * ss / (p * (p + 1)) as f64).sqrt());
    let (gfi, agfi) = match mat_inv(sig) {
        Some(sig_inv) => {
            let g: Mat = (0..p)
                .map(|i| {
                    (0..p)
                        .map(|j| {
                            (0..p)
                                .map(|k| sig_inv[i][k] * (s[k][j] - sig[k][j]))
                                .sum()
                        })
                        .collect()
                })
                .collect();
            let sis: Mat = (0..p)
                .map(|i| {
                    (0..p)
                        .map(|j| (0..p).map(|k| sig_inv[i][k] * s[k][j]).sum())
                        .collect()
                })
                .collect();
            let den = trace(&mul(&sis, &sis));
            if den > 0.0 && df > 0 {
                let gfi_v = 1.0 - trace(&mul(&g, &g)) / den;
                (
                    Some(gfi_v),
                    Some(1.0 - (q as f64 / df as f64) * (1.0 - gfi_v)),
                )
            } else {
                (None, None)
            }
        }
        None => (None, None),
    };
    FitIx {
        chisq,
        df,
        p_value,
        cmin_df,
        cfi,
        tli,
        rmsea,
        rmsea_lo,
        rmsea_hi,
        srmr,
        gfi,
        agfi,
        nfi,
        rfi,
        ifi,
    }
}

// ---------------------------------------------------------------------
// Satorra-Bentler scaling
// ---------------------------------------------------------------------

fn vech_index(p: usize) -> Vec<(usize, usize)> {
    let mut idx = Vec::with_capacity(p * (p + 1) / 2);
    for j in 0..p {
        for i in 0..=j {
            idx.push((i, j));
        }
    }
    idx
}

fn vech(m: &Mat, idx: &[(usize, usize)]) -> Vec<f64> {
    idx.iter().map(|&(i, j)| m[i][j]).collect()
}

/// Normal-theory asymptotic covariance of vech(S):
/// Gamma[(i,j),(k,l)] = Sig_ik Sig_jl + Sig_il Sig_jk.
fn gamma_normal(sig: &Mat, idx: &[(usize, usize)]) -> Mat {
    let q = idx.len();
    let mut g = zeros(q, q);
    for a in 0..q {
        let (i, j) = idx[a];
        for b in 0..q {
            let (k, l) = idx[b];
            g[a][b] = sig[i][k] * sig[j][l] + sig[i][l] * sig[j][k];
        }
    }
    g
}

/// Empirical asymptotic covariance (1/n) sum z_i z_i^T with
/// z_i = vech(x_i x_i^T - Sig) over mean-centered cases.
fn gamma_hat(rows: &[Vec<f64>], sig: &Mat, idx: &[(usize, usize)]) -> Mat {
    let q = idx.len();
    let mut g = zeros(q, q);
    let mut z = vec![0.0; q];
    for row in rows {
        for (a, &(i, j)) in idx.iter().enumerate() {
            z[a] = row[i] * row[j] - sig[i][j];
        }
        for a in 0..q {
            for b in 0..q {
                g[a][b] += z[a] * z[b];
            }
        }
    }
    let scale = 1.0 / rows.len().max(1) as f64;
    for row in g.iter_mut() {
        for v in row.iter_mut() {
            *v *= scale;
        }
    }
    g
}

fn sb_cov_and_scale(
    delta: &Mat,
    gamma: &Mat,
    ghat: &Mat,
    df: usize,
    n_obs: usize,
) -> Option<(f64, Mat)> {
    let gi = mat_inv(gamma)?;
    let t = delta.first().map_or(0, Vec::len);
    let gid = mul(&gi, delta);
    let a_mat = mul(&transpose(delta), &gid);
    let a_inv = mat_inv(&a_mat)?;
    // U = Gi - Gi Delta A^-1 Delta^T Gi ; c = tr(U Ghat)/df
    let dt_gi = mul(&transpose(delta), &gi);
    let mid = mul(&mul(&dt_gi, &a_inv), &gid);
    let q = gamma.len();
    let mut u = gi.clone();
    for i in 0..q {
        for j in 0..q {
            u[i][j] -= mid[i][j];
        }
    }
    let mut tr = 0.0;
    for i in 0..q {
        for j in 0..q {
            tr += u[i][j] * ghat[j][i];
        }
    }
    let c = tr / df.max(1) as f64;
    // Robust covariance: (2/(n-1)) A^-1 (Delta^T Gi Ghat Gi Delta) A^-1
    let meat = mul(&mul(&dt_gi, ghat), &gid);
    let cov = mul(&mul(&a_inv, &meat), &a_inv);
    let scale = 2.0 / (n_obs - 1) as f64;
    let _ = t;
    Some((
        c,
        cov.iter()
            .map(|row| row.iter().map(|v| v * scale).collect())
            .collect(),
    ))
}

// ---------------------------------------------------------------------
// Fit driver
// ---------------------------------------------------------------------

struct CbFit {
    theta: Vec<f64>,
    sigma: Mat,
    chisq: f64,
    df: usize,
    chisq_b: f64,
    df_b: usize,
    cov_ml: Option<Mat>,
    cov_sb: Option<Mat>,
    sb_c: Option<f64>,
    chisq_scaled: Option<f64>,
    chisq_b_scaled: Option<f64>,
    s: Mat,
}

fn sample_covariance(blocks: &[Vec<Vec<f64>>]) -> (Mat, Mat, usize) {
    // Flatten indicator columns in construct-major order and build
    // case rows (mean-centered) plus the sample covariance (ddof=1).
    let mut cols: Vec<Vec<f64>> = Vec::new();
    for blk in blocks {
        for col in blk {
            cols.push(col.clone());
        }
    }
    let p = cols.len();
    let n = cols.first().map_or(0, Vec::len);
    let means: Vec<f64> = cols
        .iter()
        .map(|c| c.iter().sum::<f64>() / n.max(1) as f64)
        .collect();
    let mut s = zeros(p, p);
    let mut rows: Vec<Vec<f64>> = vec![vec![0.0; p]; n];
    for i in 0..n {
        for (j, col) in cols.iter().enumerate() {
            rows[i][j] = col[i] - means[j];
        }
    }
    for i in 0..p {
        for j in 0..p {
            let mut v = 0.0;
            for row in &rows {
                v += row[i] * row[j];
            }
            s[i][j] = v / (n - 1).max(1) as f64;
        }
    }
    (s, rows, n)
}

fn baseline_chisq(s: &Mat, logdet_s: f64, n_obs: usize) -> f64 {
    let p = s.len();
    let mut sb = zeros(p, p);
    for i in 0..p {
        sb[i][i] = s[i][i];
    }
    let ld = logdet_pd(&sb).unwrap_or(0.0);
    let tr = (0..p).map(|i| s[i][i] / sb[i][i]).sum::<f64>();
    (n_obs - 1) as f64 * (ld + tr - logdet_s - p as f64)
}

fn fit_cb(
    spec: &SemSpec,
    blocks: &[Vec<Vec<f64>>],
    robust: bool,
) -> Result<(CbModel, Layout, CbFit), EngineError> {
    let (model, layout) = build_model(spec)?;
    let (s, rows, n_obs) = sample_covariance(blocks);
    let Some(logdet_s) = logdet_pd(&s) else {
        return Err(err_model(
            "Matriks kovarians sampel singular; estimasi ML tidak mungkin.",
            "The sample covariance matrix is singular; ML estimation is impossible.",
        ));
    };
    let f = |theta: &[f64]| f_ml(&model, &layout, theta, &s, logdet_s);
    let theta = bfgs(&f, &start_theta(&layout));
    let Some(sig) = sigma(&model, &layout, &theta) else {
        return Err(err_model(
            "Model tersirat singular pada optimum ML.",
            "The implied covariance is singular at the ML optimum.",
        ));
    };
    let p = model.p;
    let q = p * (p + 1) / 2;
    let chisq = (n_obs - 1) as f64 * f(&theta);
    let df = q.saturating_sub(layout.t);
    let df_b = q - p;
    let chisq_b = baseline_chisq(&s, logdet_s, n_obs);
    let cov_ml = param_cov(&f, &theta, n_obs);
    let (mut cov_sb, mut sb_c, mut chisq_scaled, mut chisq_b_scaled) =
        (None, None, None, None);
    if robust {
        let idx = vech_index(p);
        let h = 1e-6;
        let mut delta = zeros(idx.len(), layout.t);
        for i in 0..layout.t {
            let mut tp = theta.clone();
            tp[i] += h;
            let mut tm = theta.clone();
            tm[i] -= h;
            if let (Some(sp), Some(sm)) = (
                sigma(&model, &layout, &tp),
                sigma(&model, &layout, &tm),
            ) {
                let vp = vech(&sp, &idx);
                let vm = vech(&sm, &idx);
                for (r, &vi) in vp.iter().enumerate() {
                    delta[r][i] = (vi - vm[r]) / (2.0 * h);
                }
            }
        }
        let gamma = gamma_normal(&sig, &idx);
        let ghat = gamma_hat(&rows, &sig, &idx);
        if let Some((c, cov)) = sb_cov_and_scale(&delta, &gamma, &ghat, df, n_obs) {
            cov_sb = Some(cov);
            sb_c = Some(c);
            chisq_scaled = Some(chisq / c);
        }
        // Baseline (independence) scaling with analytic Jacobian.
        let mut sb_mat = zeros(p, p);
        for i in 0..p {
            sb_mat[i][i] = s[i][i];
        }
        let gamma_b = gamma_normal(&sb_mat, &idx);
        let ghat_b = gamma_hat(&rows, &sb_mat, &idx);
        let mut delta_b = zeros(idx.len(), p);
        for (r, &(i, j)) in idx.iter().enumerate() {
            if i == j {
                delta_b[r][i] = 1.0;
            }
        }
        if let Some((cb, _)) = sb_cov_and_scale(&delta_b, &gamma_b, &ghat_b, df_b, n_obs)
            && cb > 0.0
        {
            chisq_b_scaled = Some(chisq_b / cb);
        }
    }
    let fit = CbFit {
        theta,
        sigma: sig,
        chisq,
        df,
        chisq_b,
        df_b,
        cov_ml,
        cov_sb,
        sb_c,
        chisq_scaled,
        chisq_b_scaled,
        s,
    };
    Ok((model, layout, fit))
}

fn norm_cdf(z: f64) -> f64 {
    0.5 * (1.0 + libm::erf(z / core::f64::consts::SQRT_2))
}

fn zp(est: Option<f64>, se: Option<f64>) -> (Option<f64>, Option<f64>) {
    match (est, se) {
        (Some(e), Some(s)) if s > 0.0 => {
            let z = e / s;
            (Some(z), Some(2.0 * (1.0 - norm_cdf(z.abs()))))
        }
        _ => (None, None),
    }
}

fn exog_cov_idx(layout: &Layout, a: usize, b: usize) -> Option<usize> {
    layout
        .exog_cov
        .iter()
        .find(|&&((x, y), _)| x == a && y == b)
        .map(|&(_, idx)| idx)
}

// ---------------------------------------------------------------------
// References
// ---------------------------------------------------------------------

fn ref_joreskog() -> Reference {
    crate::reg::reference(
        "joreskog_1969",
        "Jöreskog, K. G. (1969). A general approach to confirmatory maximum likelihood factor analysis. Psychometrika, 34, 183.",
        "10.1007/BF02289343",
        "Estimasi maksimum likelihood model faktor konfirmatori.",
        "Maximum-likelihood estimation of confirmatory factor models.",
    )
}

fn ref_hu_bentler() -> Reference {
    crate::reg::reference(
        "hu_bentler_1999",
        "Hu, L., & Bentler, P. M. (1999). Cutoff criteria for fit indexes in covariance structure analysis: Conventional criteria versus new alternatives. Structural Equation Modeling, 6, 1.",
        "10.1080/10705519909540118",
        "Indeks fit dan kriteria potongnya.",
        "Fit indexes and their cutoff criteria.",
    )
}

fn ref_chou_1991() -> Reference {
    crate::reg::reference(
        "chou_bentler_satorra_1991",
        "Chou, C.-P., Bentler, P. M., & Satorra, A. (1991). Scaled test statistics and robust standard errors for non-normal data in covariance structure analysis: A Monte Carlo study. British Journal of Mathematical and Statistical Psychology, 44, 347.",
        "10.1111/j.2044-8317.1991.tb00966.x",
        "Statistik uji terskala Satorra-Bentler dan galat baku robust.",
        "Satorra-Bentler scaled test statistics and robust standard errors.",
    )
}

// ---------------------------------------------------------------------
// Shared ML/MLM runner
// ---------------------------------------------------------------------

fn run_cb(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    desc: MethodDescriptor,
    robust: bool,
) -> Result<MethodResult, EngineError> {
    let spec = parse_spec(request)?;
    let mut result = result_of(desc);
    let lead = split_columns(&cx.data);
    let client_groups = groups(cx, &mut result);
    let mut load_tbl = table("loadings", w("Loading faktor", "Factor loadings"), &lead)
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")));
    let mut err_tbl = table("errors", w("Varians galat", "Error variances"), &lead)
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::num("variance", w("Varians", "Variance"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10));
    let mut path_tbl = table("paths", w("Koefisien jalur", "Path coefficients"), &lead)
        .column(Column::text("from", w("Dari", "From")))
        .column(Column::text("to", w("Ke", "To")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")));
    let mut exog_tbl = table(
        "exogenous",
        w("Kovarians faktor eksogen", "Exogenous factor covariances"),
        &lead,
    )
    .column(Column::text("construct_a", w("Konstruk A", "Construct A")))
    .column(Column::text("construct_b", w("Konstruk B", "Construct B")))
    .column(Column::num("covariance", w("Kovarians", "Covariance"), 10))
    .column(Column::num("se", w("Galat baku", "Std. error"), 10));
    let mut dist_tbl = table(
        "disturbances",
        w("Varians gangguan", "Disturbance variances"),
        &lead,
    )
    .column(Column::text("construct", w("Konstruk", "Construct")))
    .column(Column::num("variance", w("Varians", "Variance"), 10))
    .column(Column::num("se", w("Galat baku", "Std. error"), 10));
    let mut fit_tbl = table("fit", w("Kecocokan model", "Model fit"), &lead)
        .column(Column::text("measure", w("Ukuran", "Measure")))
        .column(Column::num("value", w("Nilai", "Value"), 10));
    let reason = reason_absorbed();
    for group in &client_groups {
        cx.check_cancelled()?;
        let blocks = read_blocks(group, &spec)?;
        let n_obs = blocks
            .first()
            .and_then(|b| b.first())
            .map_or(0, Vec::len);
        let (model, layout, fit) = fit_cb(&spec, &blocks, robust)?;
        let cov = if robust {
            fit.cov_sb.as_ref()
        } else {
            fit.cov_ml.as_ref()
        };
        let se_of = |idx: usize| -> Option<f64> {
            cov.and_then(|c| c.get(idx).and_then(|r| r.get(idx)))
                .and_then(|v| {
                    if *v > 0.0 {
                        Some(v.sqrt())
                    } else {
                        None
                    }
                })
        };
        for j in 0..model.jcount {
            for k in 0..model.counts[j] {
                let (est, se) = match layout.load[j][k] {
                    Some(idx) => (Some(fit.theta[idx]), se_of(idx)),
                    None => (Some(1.0), None),
                };
                let (z, p) = zp(est, se);
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(txt_cell(&spec.ind_names[j][k]));
                row.push(num_cell(est, &reason));
                row.push(num_cell(se, &reason));
                row.push(num_cell(z, &reason));
                row.push(num_cell(p, &reason));
                load_tbl.row(row);
            }
        }
        for j in 0..model.jcount {
            for k in 0..model.counts[j] {
                let idx = layout.logpsi[j][k];
                let v = libm::exp(fit.theta[idx]);
                let se = se_of(idx).map(|s| v * s);
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(txt_cell(&spec.ind_names[j][k]));
                row.push(num_cell(Some(v), &reason));
                row.push(num_cell(se, &reason));
                err_tbl.row(row);
            }
        }
        for (pi, &(f, t)) in model.paths.iter().enumerate() {
            let idx = layout.path[pi];
            let est = Some(fit.theta[idx]);
            let se = se_of(idx);
            let (z, p) = zp(est, se);
            let mut row = split_cells(&group.split);
            row.push(txt_cell(&spec.names[f]));
            row.push(txt_cell(&spec.names[t]));
            row.push(num_cell(est, &reason));
            row.push(num_cell(se, &reason));
            row.push(num_cell(z, &reason));
            row.push(num_cell(p, &reason));
            path_tbl.row(row);
        }
        for (ei, &a) in model.exog.iter().enumerate() {
            for &b in model.exog.iter().skip(ei) {
                let (est, se) = if a == b {
                    let idx = layout.exog_var[ei];
                    let v = libm::exp(fit.theta[idx]);
                    (Some(v), se_of(idx).map(|s| v * s))
                } else {
                    match exog_cov_idx(&layout, a, b) {
                        Some(idx) => (Some(fit.theta[idx]), se_of(idx)),
                        None => (None, None),
                    }
                };
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[a]));
                row.push(txt_cell(&spec.names[b]));
                row.push(num_cell(est, &reason));
                row.push(num_cell(se, &reason));
                exog_tbl.row(row);
            }
        }
        for j in 0..model.jcount {
            if let Some(idx) = layout.dist[j] {
                let v = libm::exp(fit.theta[idx]);
                let se = se_of(idx).map(|s| v * s);
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(num_cell(Some(v), &reason));
                row.push(num_cell(se, &reason));
                dist_tbl.row(row);
            }
        }
        let (chi2_use, chi2_b_use) = if robust {
            (
                fit.chisq_scaled.unwrap_or(fit.chisq),
                fit.chisq_b_scaled.unwrap_or(fit.chisq_b),
            )
        } else {
            (fit.chisq, fit.chisq_b)
        };
        let ix = fit_indices(
            chi2_use,
            fit.df,
            chi2_b_use,
            fit.df_b,
            &fit.s,
            &fit.sigma,
            n_obs,
            false,
        );
        let mut measures: Vec<(&str, Option<f64>)> = Vec::new();
        if robust {
            measures.push(("sb_c", fit.sb_c));
        }
        measures.push(("chisq", Some(ix.chisq)));
        measures.push(("df", Some(ix.df as f64)));
        measures.push(("p_value", ix.p_value));
        measures.push(("cmin_df", ix.cmin_df));
        measures.push(("cfi", ix.cfi));
        measures.push(("tli", ix.tli));
        measures.push(("rmsea", ix.rmsea));
        measures.push(("srmr", ix.srmr));
        measures.push(("gfi", ix.gfi));
        measures.push(("agfi", ix.agfi));
        measures.push(("nfi", ix.nfi));
        measures.push(("rfi", ix.rfi));
        measures.push(("ifi", ix.ifi));
        for (measure, value) in measures {
            let mut row = split_cells(&group.split);
            row.push(txt_cell(measure));
            row.push(num_cell(value, &reason));
            fit_tbl.row(row);
        }
    }
    result.push(load_tbl.build());
    result.push(err_tbl.build());
    result.push(path_tbl.build());
    result.push(exog_tbl.build());
    result.push(dist_tbl.build());
    result.push(fit_tbl.build());
    Ok(result)
}

// ---------------------------------------------------------------------
// Methods
// ---------------------------------------------------------------------

struct MlMethod;

impl Method for MlMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.cb.cbsem_ml",
            "SEM berbasis kovarians (ML)",
            "Covariance-based SEM (ML)",
            "Estimasi ML model faktor reflektif dan jalur struktural dari matriks kovarians sampel, dengan galat baku Hessian.",
            "Maximum-likelihood estimation of reflective factor models and structural paths from the sample covariance matrix, with Hessian standard errors.",
            "Direct numpy/scipy ML fit (BFGS) on a synthetic reflective model (n=300): X1->M 0.46786059, M->Y 0.55554085, chi2 38.20641564 (df 49); see docs/literature/sem-cb.md",
            vec![ref_joreskog(), ref_hu_bentler()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_cb(cx, request, self.descriptor(), false)
    }
}

struct MlmMethod;

impl Method for MlmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.cb.cbsem_mlm",
            "SEM berbasis kovarians (MLM)",
            "Covariance-based SEM (MLM)",
            "Estimasi ML dengan skala Satorra-Bentler dan galat baku robust sandwich.",
            "ML estimation with Satorra-Bentler scaling and robust sandwich standard errors.",
            "Direct numpy/scipy ML fit with Satorra-Bentler scaling on a synthetic reflective model (n=300): scaling c 0.98200629, scaled chi2 38.90648784; see docs/literature/sem-cb.md",
            vec![ref_joreskog(), ref_chou_1991()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_cb(cx, request, self.descriptor(), true)
    }
}

struct FitIndicesMethod;

impl Method for FitIndicesMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.cb.fit_indices_report",
            "Laporan indeks fit SEM",
            "SEM fit indices report",
            "Indeks fit lengkap model ML termasuk interval kepercayaan RMSEA 90%.",
            "Complete fit indexes of the ML model including the 90% RMSEA confidence interval.",
            "Direct numpy/scipy ML fit on a synthetic reflective model (n=300): CFI 1.00000000, TLI 1.00497245, RMSEA 0.00000000 (90% CI 0.00000000-0.02033584), SRMR 0.02636392; see docs/literature/sem-cb.md",
            vec![ref_joreskog(), ref_hu_bentler()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("fit_indices", w("Indeks fit", "Fit indexes"), &lead)
            .column(Column::text("measure", w("Ukuran", "Measure")))
            .column(Column::num("value", w("Nilai", "Value"), 10));
        let reason = reason_absorbed();
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let n_obs = blocks
                .first()
                .and_then(|b| b.first())
                .map_or(0, Vec::len);
            let (_model, _layout, fit) = fit_cb(&spec, &blocks, false)?;
            let ix = fit_indices(
                fit.chisq,
                fit.df,
                fit.chisq_b,
                fit.df_b,
                &fit.s,
                &fit.sigma,
                n_obs,
                true,
            );
            let measures: [(&str, Option<f64>); 15] = [
                ("chisq", Some(ix.chisq)),
                ("df", Some(ix.df as f64)),
                ("p_value", ix.p_value),
                ("cmin_df", ix.cmin_df),
                ("cfi", ix.cfi),
                ("tli", ix.tli),
                ("rmsea", ix.rmsea),
                ("rmsea_lo", ix.rmsea_lo),
                ("rmsea_hi", ix.rmsea_hi),
                ("srmr", ix.srmr),
                ("gfi", ix.gfi),
                ("agfi", ix.agfi),
                ("nfi", ix.nfi),
                ("rfi", ix.rfi),
                ("ifi", ix.ifi),
            ];
            for (measure, value) in measures {
                let mut row = split_cells(&group.split);
                row.push(txt_cell(measure));
                row.push(num_cell(value, &reason));
                tbl.row(row);
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(MlMethod);
    registry.register(MlmMethod);
    registry.register(FitIndicesMethod);
}
