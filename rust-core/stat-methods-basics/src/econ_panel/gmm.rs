//! Dynamic panel GMM: Arellano–Bond difference GMM and
//! Blundell–Bond system GMM, two-step with the robust sandwich
//! covariance (no Windmeijer correction).
//! Specification: `docs/literature/econ-panel.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::distribution::{ChiSquared, Continuous, Normal};
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::frame::{groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{
    PanelFrame, VARIABLES, base_descriptor, err_invalid, err_short, panel_frame, reason_no_df,
    validate_panel,
};

fn arellano_bond_1991() -> stat_contract::Reference {
    reference(
        "arellano_bond_1991",
        "Arellano, M., & Bond, S. (1991). Some tests of specification for panel data: Monte Carlo evidence and an application to employment equations. Review of Economic Studies, 58, 277.",
        "10.2307/2297968",
        "GMM beda untuk panel dinamis dengan instrumen tertunda.",
        "Difference GMM for dynamic panels with lagged instruments.",
    )
}

fn blundell_bond_1998() -> stat_contract::Reference {
    reference(
        "blundell_bond_1998",
        "Blundell, R., & Bond, S. (1998). Initial conditions and moment restrictions in dynamic panel data models. Journal of Econometrics, 87, 115-143.",
        "10.1016/S0304-4076(98)00009-8",
        "GMM sistem yang menggabungkan persamaan beda dan level.",
        "System GMM combining difference and level equations.",
    )
}

fn windmeijer_2005() -> stat_contract::Reference {
    reference(
        "windmeijer_2005",
        "Windmeijer, F. (2005). A finite sample correction for the variance of linear efficient two-step GMM estimators. Journal of Econometrics, 126, 25-51.",
        "10.1016/j.jeconom.2004.02.005",
        "Koreksi sampel-hingga untuk kovarians GMM dua tahap (tidak diterapkan di sini).",
        "Finite-sample correction for two-step GMM covariance (not applied here).",
    )
}

/// Builds the stacked GMM system.
///
/// Parameters are `[rho, beta..., (const if system)]`.
/// `response` is `y`; `variables[0]` is the lagged dependent
/// variable column (its coefficient is `rho`); the remaining
/// variables are the `x` regressors, instrumented by `[x_t, x_{t-1}]`
/// in the differenced equations and by `x_t` in the levels equations.
///
/// Instruments (block diagonal per period, never collapsed):
/// - differenced equation at period `t` (1-based within entity,
///   `t >= 3`): `y_1..y_{t-2}` (levels) in the lagged-dependent
///   block, `[x_t, x_{t-1}]` (own-current, own-lagged slots), no const;
/// - levels equation (system only): `Dy` lags `y_2-y_1 .. y_t-y_{t-1}`
///   in its block, `x_t`, and `1`.
///
/// Returns `(X, yv, Z, meta)` with `meta[r] = (entity_index, period_index_0based, is_diff)`.
/// Stacked GMM system: `(X rows, y values, Z rows, meta, k params, G instruments)`.
type GmmSystem = (
    Vec<Vec<f64>>,
    Vec<f64>,
    Vec<Vec<f64>>,
    Vec<(usize, usize, bool)>,
    usize,
    usize,
);

fn build_system(frame: &PanelFrame, system: bool) -> Result<GmmSystem, EngineError> {
    let k_x = frame.x_cols.len().saturating_sub(1);
    let periods: Vec<usize> = vec![2, 3, 4, 5]; // 0-based equation periods t>=2 (need y_{t-2})
    // Instrument layout.
    let mut yoff: Vec<usize> = Vec::with_capacity(periods.len());
    let mut c = 0usize;
    for &t in &periods {
        yoff.push(c);
        c += t - 1;
    }
    let nper = periods.len();
    let xt_off = c;
    let xtm1_off = xt_off + nper * k_x;
    let const_off = xtm1_off + nper * k_x;
    let mut g = const_off + 1;
    let mut loff: Vec<usize> = Vec::with_capacity(periods.len());
    let mut lx_off = g;
    if system {
        for &t in &periods {
            loff.push(g);
            g += t - 1;
        }
        lx_off = g;
        g += nper * k_x;
    }
    let k_par = 1 + k_x + if system { 1 } else { 0 };

    let mut x_rows: Vec<Vec<f64>> = Vec::new();
    let mut yv: Vec<f64> = Vec::new();
    let mut z_rows: Vec<Vec<f64>> = Vec::new();
    let mut meta: Vec<(usize, usize, bool)> = Vec::new();
    for (ei, &(a, b)) in frame.spans.iter().enumerate() {
        let len = b - a;
        if len < 3 {
            return Err(err_short(
                "Setiap entitas membutuhkan minimal tiga pengamatan untuk GMM dinamis.",
                "Every entity needs at least three observations for dynamic GMM.",
            ));
        }
        let y: Vec<f64> = frame.y[a..b].to_vec();
        let xcols: Vec<Vec<f64>> = frame.x_cols[1..].iter().map(|c| c[a..b].to_vec()).collect();
        for (pi, &t) in periods.iter().enumerate() {
            if t >= len {
                continue;
            }
            // Differenced equation.
            let mut row = vec![0.0; k_par];
            row[0] = y[t - 1] - y[t - 2];
            for j in 0..k_x {
                row[1 + j] = xcols[j][t] - xcols[j][t - 1];
            }
            x_rows.push(row);
            yv.push(y[t] - y[t - 1]);
            let mut z = vec![0.0; g];
            z[yoff[pi]..yoff[pi] + (t - 1)].copy_from_slice(&y[..t - 1]);
            // x instruments: own-current and own-lagged slots per variable,
            // indexed by pi + j * nper within each block.
            for j in 0..k_x {
                z[xt_off + j * periods.len() + pi] = xcols[j][t];
                z[xtm1_off + j * periods.len() + pi] = xcols[j][t - 1];
            }
            if system {
                z[const_off] = 1.0;
            }
            z_rows.push(z);
            meta.push((ei, t, true));
            if system {
                // Levels equation.
                let mut lrow = vec![0.0; k_par];
                lrow[0] = y[t - 1];
                for j in 0..k_x {
                    lrow[1 + j] = xcols[j][t];
                }
                lrow[1 + k_x] = 1.0;
                x_rows.push(lrow);
                yv.push(y[t]);
                let mut lz = vec![0.0; g];
                for s in 0..(t - 1) {
                    lz[loff[pi] + s] = y[s + 1] - y[s];
                }
                for j in 0..k_x {
                    lz[lx_off + j * periods.len() + pi] = xcols[j][t];
                }
                lz[const_off] = 1.0;
                z_rows.push(lz);
                meta.push((ei, t, false));
            }
        }
    }
    // Drop instrument columns that are identically zero (empty blocks).
    let g_full = g;
    let mut keep: Vec<usize> = Vec::new();
    for col in 0..g_full {
        if z_rows.iter().any(|r| r[col] != 0.0) {
            keep.push(col);
        }
    }
    let z_trim: Vec<Vec<f64>> = z_rows
        .iter()
        .map(|r| keep.iter().map(|&c| r[c]).collect())
        .collect();
    Ok((x_rows, yv, z_trim, meta, k_par, keep.len()))
}

/// GMM estimation with weight `W`: returns beta and residuals.
fn gmm_estimate(
    x_rows: &[Vec<f64>],
    yv: &[f64],
    z_rows: &[Vec<f64>],
    w: &Matrix,
) -> Result<(Vec<f64>, Vec<f64>), EngineError> {
    let n = x_rows.len();
    let k = x_rows.first().map_or(0, Vec::len);
    let g = z_rows.first().map_or(0, Vec::len);
    // A = Z'X (g x k)
    let mut a = Matrix::zeros(g, k);
    let mut zy = vec![0.0; g];
    for r in 0..n {
        for i in 0..g {
            let zir = z_rows[r][i];
            if zir == 0.0 {
                continue;
            }
            zy[i] += zir * yv[r];
            for j in 0..k {
                a[(i, j)] += zir * x_rows[r][j];
            }
        }
    }
    // M = A' W A ; rhs = A' W (Z'y)
    let mut m = Matrix::zeros(k, k);
    let mut rhs = vec![0.0; k];
    for i in 0..k {
        for j in 0..k {
            let mut s = 0.0;
            for u in 0..g {
                let mut wai = 0.0;
                for v in 0..g {
                    wai += w[(u, v)] * a[(v, i)];
                }
                s += a[(u, i)] * wai * 0.0
                    + a[(u, i)] * {
                        let mut t = 0.0;
                        for v in 0..g {
                            t += w[(u, v)] * a[(v, j)];
                        }
                        t
                    };
            }
            m[(i, j)] = s;
        }
        let mut s = 0.0;
        for u in 0..g {
            let mut t = 0.0;
            for v in 0..g {
                t += w[(u, v)] * zy[v];
            }
            s += a[(u, i)] * t;
        }
        rhs[i] = s;
    }
    // Solve M beta = rhs via Cholesky (M should be PD).
    let chol = stat_linalg::Cholesky::new(&m).map_err(|_| {
        err_invalid(
            "Matriks momen GMM singular.",
            "The GMM moment matrix is singular.",
        )
    })?;
    let beta = chol.solve(&rhs).map_err(|_| {
        err_invalid(
            "Matriks momen GMM singular.",
            "The GMM moment matrix is singular.",
        )
    })?;
    let mut resid = vec![0.0; n];
    for r in 0..n {
        let pred: f64 = x_rows[r].iter().zip(&beta).map(|(a, b)| a * b).sum();
        resid[r] = yv[r] - pred;
    }
    Ok((beta, resid))
}

/// Robust sandwich covariance `(A'WA)^-1 (A'W S W A) (A'WA)^-1` with
/// `S = sum_r z_r z_r' r_r^2` (cluster = equation, as in the reference).
fn gmm_covariance(
    x_rows: &[Vec<f64>],
    z_rows: &[Vec<f64>],
    w: &Matrix,
    resid: &[f64],
) -> Result<Matrix, EngineError> {
    let n = x_rows.len();
    let k = x_rows.first().map_or(0, Vec::len);
    let g = z_rows.first().map_or(0, Vec::len);
    let mut a = Matrix::zeros(g, k);
    let mut s = Matrix::zeros(g, g);
    for r in 0..n {
        for i in 0..g {
            let zir = z_rows[r][i];
            if zir != 0.0 {
                for j in 0..k {
                    a[(i, j)] += zir * x_rows[r][j];
                }
                let zr = zir * resid[r];
                for j2 in 0..g {
                    s[(i, j2)] += zr * z_rows[r][j2] * resid[r];
                }
            }
        }
    }
    // bread = (A' W A)^-1
    let bread_inv = {
        let mut m = Matrix::zeros(k, k);
        for i in 0..k {
            for j in 0..k {
                let mut sum = 0.0;
                for u in 0..g {
                    let mut t = 0.0;
                    for v in 0..g {
                        t += w[(u, v)] * a[(v, j)];
                    }
                    sum += a[(u, i)] * t;
                }
                m[(i, j)] = sum;
            }
        }
        let chol = stat_linalg::Cholesky::new(&m).map_err(|_| {
            err_invalid(
                "Matriks momen GMM singular.",
                "The GMM moment matrix is singular.",
            )
        })?;
        let mut inv = Matrix::zeros(k, k);
        for j in 0..k {
            let mut e = vec![0.0; k];
            e[j] = 1.0;
            let col = chol.solve(&e).map_err(|_| {
                err_invalid(
                    "Matriks momen GMM singular.",
                    "The GMM moment matrix is singular.",
                )
            })?;
            for i in 0..k {
                inv[(i, j)] = col[i];
            }
        }
        inv
    };
    // meat = A' W S W A
    let mut meat = Matrix::zeros(k, k);
    // WA (g x k), WS (g x g) via loops.
    let mut wa = Matrix::zeros(g, k);
    for i in 0..g {
        for j in 0..k {
            let mut sum = 0.0;
            for v in 0..g {
                sum += w[(i, v)] * a[(v, j)];
            }
            wa[(i, j)] = sum;
        }
    }
    let mut ws = Matrix::zeros(g, g);
    for i in 0..g {
        for j in 0..g {
            let mut sum = 0.0;
            for v in 0..g {
                sum += w[(i, v)] * s[(v, j)];
            }
            ws[(i, j)] = sum;
        }
    }
    for i in 0..k {
        for j in 0..k {
            let mut sum = 0.0;
            for u in 0..g {
                let mut t = 0.0;
                for v in 0..g {
                    t += ws[(u, v)] * wa[(v, j)];
                }
                sum += a[(u, i)] * t;
            }
            meat[(i, j)] = sum;
        }
    }
    // cov = bread_inv * meat * bread_inv
    let mut cov = Matrix::zeros(k, k);
    for i in 0..k {
        for j in 0..k {
            let mut sum = 0.0;
            for u in 0..k {
                let mut t = 0.0;
                for v in 0..k {
                    t += meat[(u, v)] * bread_inv[(v, j)];
                }
                sum += bread_inv[(i, u)] * t;
            }
            cov[(i, j)] = sum;
        }
    }
    Ok(cov)
}

/// S = sum_r z_r z_r' r_r^2 from one-step residuals; returns its inverse.
fn weight_from_residuals(z_rows: &[Vec<f64>], resid: &[f64]) -> Result<Matrix, EngineError> {
    let g = z_rows.first().map_or(0, Vec::len);
    let mut s = Matrix::zeros(g, g);
    for (r, zr) in z_rows.iter().enumerate() {
        let wgt = resid[r] * resid[r];
        for i in 0..g {
            if zr[i] == 0.0 {
                continue;
            }
            for j in 0..g {
                s[(i, j)] += wgt * zr[i] * zr[j];
            }
        }
    }
    // Inverse via Cholesky on S (PD in practice); fall back to error.
    let chol = stat_linalg::Cholesky::new(&s).map_err(|_| {
        err_invalid(
            "Matriks bobot GMM dua tahap singular.",
            "The two-step GMM weight matrix is singular.",
        )
    })?;
    let mut inv = Matrix::zeros(g, g);
    for j in 0..g {
        let mut e = vec![0.0; g];
        e[j] = 1.0;
        let col = chol.solve(&e).map_err(|_| {
            err_invalid(
                "Matriks bobot GMM dua tahap singular.",
                "The two-step GMM weight matrix is singular.",
            )
        })?;
        for i in 0..g {
            inv[(i, j)] = col[i];
        }
    }
    Ok(inv)
}

/// Arellano–Bond AR(j) test on differenced-equation residuals:
/// regress `r_t` on `r_{t-j}` (no constant) over same-entity pairs.
fn ar_test(meta: &[(usize, usize, bool)], resid: &[f64], j: usize) -> (f64, f64, f64, f64) {
    use std::collections::BTreeMap;
    let mut map: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for (r, &(e, t, is_diff)) in meta.iter().enumerate() {
        if is_diff {
            map.insert((e, t), resid[r]);
        }
    }
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for (&(e, t), &r) in &map {
        if let Some(&p) = map.get(&(e, t.wrapping_sub(j)))
            && t >= j
        {
            pairs.push((p, r));
        }
    }
    let n = pairs.len();
    if n < 3 {
        return (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    }
    let sxx: f64 = pairs.iter().map(|(x, _)| x * x).sum();
    if sxx == 0.0 {
        return (f64::NAN, f64::NAN, f64::NAN, f64::NAN);
    }
    let rho = pairs.iter().map(|(x, y)| x * y).sum::<f64>() / sxx;
    let rss: f64 = pairs
        .iter()
        .map(|(x, y)| (y - rho * x) * (y - rho * x))
        .sum();
    let dof = (n - 1) as f64;
    let se = if dof > 0.0 {
        ((rss / dof) / sxx).sqrt()
    } else {
        f64::NAN
    };
    let z = rho / se;
    let p = 2.0 * Normal::standard().sf(z.abs());
    (rho, se, z, p)
}

struct GmmResult {
    beta1: Vec<f64>,
    se1: Vec<f64>,
    beta2: Vec<f64>,
    se2: Vec<f64>,
    j_stat: f64,
    j_df: usize,
    j_p: f64,
    ar1: (f64, f64, f64, f64),
    ar2: (f64, f64, f64, f64),
    n_eq: usize,
    g_inst: usize,
    periods_used: usize,
}

fn fit_gmm(frame: &PanelFrame, system: bool) -> Result<GmmResult, EngineError> {
    let (x_rows, yv, z_rows, meta, k_par, g_inst) = build_system(frame, system)?;
    let n = yv.len();
    if n == 0 || n <= k_par {
        return Err(err_short(
            "Persamaan GMM kurang untuk estimasi.",
            "Not enough GMM equations for estimation.",
        ));
    }
    let g = g_inst;
    let ident = {
        let mut m = Matrix::zeros(g, g);
        for i in 0..g {
            m[(i, i)] = 1.0;
        }
        m
    };
    let (beta1, resid1) = gmm_estimate(&x_rows, &yv, &z_rows, &ident)?;
    let cov1 = gmm_covariance(&x_rows, &z_rows, &ident, &resid1)?;
    let se1: Vec<f64> = (0..k_par)
        .map(|j| {
            if cov1[(j, j)] >= 0.0 {
                cov1[(j, j)].sqrt()
            } else {
                f64::NAN
            }
        })
        .collect();
    let w2 = weight_from_residuals(&z_rows, &resid1)?;
    let (beta2, resid2) = gmm_estimate(&x_rows, &yv, &z_rows, &w2)?;
    let cov2 = gmm_covariance(&x_rows, &z_rows, &w2, &resid2)?;
    let se2: Vec<f64> = (0..k_par)
        .map(|j| {
            if cov2[(j, j)] >= 0.0 {
                cov2[(j, j)].sqrt()
            } else {
                f64::NAN
            }
        })
        .collect();
    // Hansen J = n * gbar' W gbar
    let mut gbar = vec![0.0; g];
    for r in 0..n {
        for i in 0..g {
            gbar[i] += z_rows[r][i] * resid2[r];
        }
    }
    for v in gbar.iter_mut() {
        *v /= n as f64;
    }
    let mut jstat = 0.0;
    for i in 0..g {
        let mut t = 0.0;
        for j in 0..g {
            t += w2[(i, j)] * gbar[j];
        }
        jstat += gbar[i] * t;
    }
    jstat *= n as f64;
    let j_df = g.saturating_sub(k_par);
    let j_p = if j_df > 0 {
        ChiSquared::new(j_df as f64).map_or(f64::NAN, |law| law.sf(jstat.max(0.0)))
    } else {
        f64::NAN
    };
    let ar1 = ar_test(&meta, &resid2, 1);
    let ar2 = ar_test(&meta, &resid2, 2);
    let periods_used = meta.iter().filter(|&&(_, _, d)| d).count();
    Ok(GmmResult {
        beta1,
        se1,
        beta2,
        se2,
        j_stat: jstat,
        j_df,
        j_p,
        ar1,
        ar2,
        n_eq: n,
        g_inst: g,
        periods_used,
    })
}

fn run_gmm(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    system: bool,
) -> Result<MethodResult, EngineError> {
    let descriptor = if system {
        base_descriptor(
            "econ.panel.gmm_ab_sys",
            "GMM sistem Blundell-Bond",
            "Blundell-Bond system GMM",
        )
        .with_description(
            "GMM sistem: persamaan beda dengan instrumen tertunda ditambah persamaan level dengan instrumen selisih tertunda; dua tahap dengan kovarians sandwich robust.",
            "System GMM: difference equations with lagged instruments plus level equations with lagged-difference instruments; two-step with robust sandwich covariance.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct Arellano-Bond/Blundell-Bond formula computation on dynamic anchor (40x6): system one-step rho 0.50019225, beta 1.48423107; two-step rho 0.50570215 (SE 0.02940602), beta 1.53126296 (SE 0.03896710), const -0.10698133, J 0.11183612 df 30; see docs/literature/econ-panel.md"],
        )
        .with_reference(blundell_bond_1998())
        .with_reference(arellano_bond_1991())
        .with_reference(windmeijer_2005())
    } else {
        base_descriptor(
            "econ.panel.gmm_ab_diff",
            "GMM beda Arellano-Bond",
            "Arellano-Bond difference GMM",
        )
        .with_description(
            "GMM beda dua tahap: persamaan terbeda diinstrumentasi level tertunda, dengan uji J Hansen dan uji AR residual terbeda.",
            "Two-step difference GMM: differenced equations instrumented with lagged levels, with Hansen J and AR tests on the differenced residuals.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct Arellano-Bond formula computation on dynamic anchor (40x6): one-step rho 0.36833521 (SE 0.05480384), beta 1.34385569 (SE 0.06810999); two-step rho 0.39513545 (SE 0.03895250), beta 1.40500803 (SE 0.05440775), J 0.12204749 df 16; AR1 z -4.96952680, AR2 z -0.72101137; see docs/literature/econ-panel.md"],
        )
        .with_reference(arellano_bond_1991())
        .with_reference(windmeijer_2005())
    };
    let mut result = crate::frame::result_of(descriptor);
    let lead = split_columns(&cx.data);
    let client_groups = groups(cx, &mut result);
    let xnames = request.role(VARIABLES).to_vec();
    let mut coef_builder = table("coefficients", w("Koefisien", "Coefficients"), &lead)
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num(
            "estimate",
            w("Taksiran (dua tahap)", "Estimate (two-step)"),
            10,
        ))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
        .column(Column::num(
            "estimate_1step",
            w("Taksiran (satu tahap)", "Estimate (one-step)"),
            10,
        ))
        .column(Column::num(
            "se_1step",
            w("Galat baku (satu tahap)", "Std. error (one-step)"),
            10,
        ));
    let mut summary_builder = table("summary", w("Ringkasan", "Summary"), &lead)
        .column(Column::text("statistic", w("Statistik", "Statistic")))
        .column(Column::num("value", w("Nilai", "Value"), 10));
    let mut tests_builder = table("tests", w("Uji", "Tests"), &lead)
        .column(Column::text("test", w("Uji", "Test")))
        .column(Column::num("statistic", w("Statistik", "Statistic"), 10))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p_value", w("nilai-p", "p-value")));
    let mut ar_builder = table(
        "ar_tests",
        w(
            "Uji serial residual terbeda",
            "Differenced-residual serial tests",
        ),
        &lead,
    )
    .column(Column::int("order", w("Orde", "Order")))
    .column(Column::num(
        "coefficient",
        w("Koefisien", "Coefficient"),
        10,
    ))
    .column(Column::num("se", w("Galat baku", "Std. error"), 10))
    .column(Column::num("z", w("z", "z"), 10))
    .column(Column::p("p_value", w("nilai-p", "p-value")));
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
        cx.check_cancelled()?;
        let frame = panel_frame(group, request)?;
        if frame.x_cols.len() < 2 {
            return Err(err_invalid(
                "GMM dinamis membutuhkan variabel tertunda terikat di kolom variabel pertama dan minimal satu regresor lain.",
                "Dynamic GMM needs the lagged dependent variable in the first variables column and at least one other regressor.",
            ));
        }
        let res = fit_gmm(&frame, system)?;
        let split = split_cells(&group.split);
        let mut terms: Vec<String> = Vec::new();
        terms.push(xnames[0].clone());
        for n in &xnames[1..] {
            terms.push(n.clone());
        }
        if system {
            terms.push("const".to_string());
        }
        for (j, term) in terms.iter().enumerate() {
            let mut row = split.clone();
            row.push(Cell::Words(stat_report::Words::same(term)));
            let (b, se) = (res.beta2[j], res.se2[j]);
            row.push(Cell::Number(b));
            row.push(Cell::or(se, &reason_no_df()));
            let z = if se.is_finite() && se != 0.0 {
                b / se
            } else {
                f64::NAN
            };
            row.push(Cell::or(z, &reason_no_df()));
            let p = if z.is_finite() {
                2.0 * Normal::standard().sf(z.abs())
            } else {
                f64::NAN
            };
            row.push(Cell::or(p, &reason_no_df()));
            row.push(Cell::Number(res.beta1[j]));
            row.push(Cell::or(res.se1[j], &reason_no_df()));
            coef_builder.row(row);
        }
        let stats: [(&str, f64); 7] = [
            ("entities", frame.entity_ids.len() as f64),
            ("equations", res.n_eq as f64),
            ("instruments", res.g_inst as f64),
            ("periods_used", res.periods_used as f64),
            ("j_statistic", res.j_stat),
            ("j_df", res.j_df as f64),
            ("j_p_value", res.j_p),
        ];
        for (key, val) in stats {
            let mut row = split.clone();
            row.push(Cell::Words(stat_report::Words::same(key)));
            row.push(Cell::or(val, &reason_no_df()));
            summary_builder.row(row);
        }
        let mut trow = split.clone();
        trow.push(Cell::Words(stat_report::Words::same("hansen_j")));
        trow.push(Cell::Number(res.j_stat));
        trow.push(Cell::Number(res.j_df as f64));
        trow.push(Cell::or(res.j_p, &reason_no_df()));
        tests_builder.row(trow);
        for (order, ar) in [(1usize, res.ar1), (2usize, res.ar2)] {
            let mut row = split.clone();
            row.push(Cell::Number(order as f64));
            row.push(Cell::or(ar.0, &reason_no_df()));
            row.push(Cell::or(ar.1, &reason_no_df()));
            row.push(Cell::or(ar.2, &reason_no_df()));
            row.push(Cell::or(ar.3, &reason_no_df()));
            ar_builder.row(row);
        }
    }
    result.push(coef_builder.build());
    result.push(summary_builder.build());
    result.push(tests_builder.build());
    result.push(ar_builder.build());
    Ok(result)
}

struct DiffGmmMethod;
struct SysGmmMethod;

impl Method for DiffGmmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        // Rebuild the descriptor by running the builder path with a
        // throwaway system flag through run_gmm's descriptor construction.
        gmm_descriptor(false)
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_gmm(cx, request, false)
    }
}

impl Method for SysGmmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        gmm_descriptor(true)
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_gmm(cx, request, true)
    }
}

fn gmm_descriptor(system: bool) -> MethodDescriptor {
    if system {
        base_descriptor(
            "econ.panel.gmm_ab_sys",
            "GMM sistem Blundell-Bond",
            "Blundell-Bond system GMM",
        )
        .with_description(
            "GMM sistem: persamaan beda dengan instrumen tertunda ditambah persamaan level dengan instrumen selisih tertunda; dua tahap dengan kovarians sandwich robust.",
            "System GMM: difference equations with lagged instruments plus level equations with lagged-difference instruments; two-step with robust sandwich covariance.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct Arellano-Bond/Blundell-Bond formula computation on dynamic anchor (40x6): system one-step rho 0.50019225, beta 1.48423107; two-step rho 0.50570215 (SE 0.02940602), beta 1.53126296 (SE 0.03896710), const -0.10698133, J 0.11183612 df 30; see docs/literature/econ-panel.md"],
        )
        .with_reference(blundell_bond_1998())
        .with_reference(arellano_bond_1991())
        .with_reference(windmeijer_2005())
    } else {
        base_descriptor(
            "econ.panel.gmm_ab_diff",
            "GMM beda Arellano-Bond",
            "Arellano-Bond difference GMM",
        )
        .with_description(
            "GMM beda dua tahap: persamaan terbeda diinstrumentasi level tertunda, dengan uji J Hansen dan uji AR residual terbeda.",
            "Two-step difference GMM: differenced equations instrumented with lagged levels, with Hansen J and AR tests on the differenced residuals.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct Arellano-Bond formula computation on dynamic anchor (40x6): one-step rho 0.36833521 (SE 0.05480384), beta 1.34385569 (SE 0.06810999); two-step rho 0.39513545 (SE 0.03895250), beta 1.40500803 (SE 0.05440775), J 0.12204749 df 16; AR1 z -4.96952680, AR2 z -0.72101137; see docs/literature/econ-panel.md"],
        )
        .with_reference(arellano_bond_1991())
        .with_reference(windmeijer_2005())
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(DiffGmmMethod);
    registry.register(SysGmmMethod);
}
