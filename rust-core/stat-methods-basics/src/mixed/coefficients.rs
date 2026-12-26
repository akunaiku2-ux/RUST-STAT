//! Linear mixed model core computations: profile (restricted) likelihood
//! estimation of the variance components with Nelder-Mead, generalised least
//! squares for the fixed effects, and conditional modes of the random
//! effects. Specification: `docs/literature/mixed.md`.

use stat_linalg::{Cholesky, Matrix};

use crate::reg::coefficients::total;

/// A linear mixed model fit with one grouping factor.
pub struct Lmm {
    /// Fixed-effect coefficients per term.
    pub beta: Vec<f64>,
    /// Standard errors per term.
    pub se: Vec<Option<f64>>,
    /// Residual standard deviation.
    pub sigma: f64,
    /// Random-intercept variance.
    pub var_intercept: f64,
    /// Random-slope variance, when a slope was requested.
    pub var_slope: Option<f64>,
    /// Intercept-slope correlation, when both variances are positive.
    pub corr: Option<f64>,
    /// Conditional modes per group: intercept, then slope when requested.
    pub blups: Vec<Vec<f64>>,
    /// -2 times the maximised restricted (REML) or ordinary (ML)
    /// log-likelihood, on the criterion scale lme4 prints.
    pub criterion: f64,
    /// Ordinary log-likelihood at the estimates.
    pub loglik: f64,
    /// Optimiser iterations of the reported candidate.
    pub iterations: usize,
}

/// The profiled criterion and estimates at a relative covariance `lam`
/// (the group covariance is sigma^2 * lam).
struct Profiled {
    criterion: f64,
    beta: Vec<f64>,
    sigma2: f64,
    rss: f64,
    sum_logdet: f64,
    xtx: Matrix,
}

/// log |M| of a symmetric positive definite matrix from its Cholesky factor.
fn logdet(chol: &Cholesky, rows: usize) -> f64 {
    let l = chol.l();
    2.0 * total((0..rows).map(|i| libm::log(l[(i, i)])))
}

/// The random-effects design row of case `row`: intercept, then the slope
/// column when one is fitted.
fn z_row(x: &Matrix, row: usize, slope_col: Option<usize>) -> Vec<f64> {
    match slope_col {
        Some(col) => vec![1.0, x[(row, col)]],
        None => vec![1.0],
    }
}

/// Evaluates the profile criterion at relative covariance `lam` (q by q).
/// Returns `None` on a singular system or non-finite arithmetic.
fn profiled(
    x: &Matrix,
    y: &[f64],
    group_rows: &[Vec<usize>],
    slope_col: Option<usize>,
    lam: &Matrix,
    reml: bool,
) -> Option<Profiled> {
    let (n, p) = (y.len(), x.columns());
    let q = lam.rows();
    let mut xtx = Matrix::zeros(p, p);
    let mut xty = vec![0.0; p];
    let mut sum_logdet = 0.0;
    let mut inverses: Vec<Matrix> = Vec::with_capacity(group_rows.len());
    for rows in group_rows {
        let m = rows.len();
        // V-tilde_i = I + Z_i lam Z_i'.
        let v_tilde = Matrix::from_fn(m, m, |a, b| {
            let za = z_row(x, rows[a], slope_col);
            let zb = z_row(x, rows[b], slope_col);
            let quad = total((0..q).map(|u| za[u] * total((0..q).map(|v| lam[(u, v)] * zb[v]))));
            f64::from(a == b) + quad
        });
        let chol = Cholesky::new(&v_tilde).ok()?;
        sum_logdet += logdet(&chol, m);
        let inv = chol.inverse().ok()?;
        for a in 0..m {
            for i in 0..p {
                xty[i] += x[(rows[a], i)] * total((0..m).map(|b| inv[(a, b)] * y[rows[b]]));
                for j in 0..p {
                    xtx[(i, j)] +=
                        x[(rows[a], i)] * total((0..m).map(|b| inv[(a, b)] * x[(rows[b], j)]));
                }
            }
        }
        inverses.push(inv);
    }
    let chol_xtx = Cholesky::new(&xtx).ok()?;
    let beta = chol_xtx.solve(&xty).ok()?;
    let mut rss = 0.0;
    for (gi, rows) in group_rows.iter().enumerate() {
        let inv = &inverses[gi];
        let resid: Vec<f64> = rows
            .iter()
            .map(|&r| y[r] - total((0..p).map(|j| x[(r, j)] * beta[j])))
            .collect();
        rss += total(
            resid
                .iter()
                .enumerate()
                .map(|(a, &ra)| ra * total((0..rows.len()).map(|b| inv[(a, b)] * resid[b]))),
        );
    }
    if rss <= 0.0 || !rss.is_finite() {
        return None;
    }
    let dof = if reml { n - p } else { n };
    let sigma2 = rss / dof as f64;
    let logdet_xtx = logdet(&chol_xtx, p);
    let criterion = if reml {
        dof as f64 * libm::log(std::f64::consts::TAU * sigma2)
            + sum_logdet
            + logdet_xtx
            + dof as f64
    } else {
        n as f64 * libm::log(std::f64::consts::TAU * sigma2) + sum_logdet + n as f64
    };
    if !criterion.is_finite() || beta.iter().any(|b| !b.is_finite()) {
        return None;
    }
    Some(Profiled {
        criterion,
        beta,
        sigma2,
        rss,
        sum_logdet,
        xtx,
    })
}

/// One Nelder-Mead vertex: parameters and criterion value.
struct Vertex {
    params: Vec<f64>,
    value: f64,
}

/// Minimises `f` by Nelder-Mead from `start` with initial simplex steps of
/// 0.5, returning the optimum, its value and the iteration count. Criterion
/// evaluations that fail count as +infinity. Returns `None` when no vertex
/// ever evaluates finitely.
fn nelder_mead<F: Fn(&[f64]) -> Option<f64>>(
    start: &[f64],
    f: &F,
) -> Option<(Vec<f64>, f64, usize)> {
    let dim = start.len();
    let value = |params: &[f64]| f(params).unwrap_or(f64::INFINITY);
    let mut simplex: Vec<Vertex> = Vec::with_capacity(dim + 1);
    simplex.push(Vertex {
        params: start.to_vec(),
        value: value(start),
    });
    for i in 0..dim {
        let mut params = start.to_vec();
        params[i] += 0.5;
        simplex.push(Vertex {
            value: value(&params),
            params,
        });
    }
    let sort = |simplex: &mut [Vertex]| {
        simplex.sort_by(|a, b| a.value.total_cmp(&b.value));
    };
    sort(&mut simplex);
    if !simplex[0].value.is_finite() {
        return None;
    }
    let eval_at = |params: &[f64]| Vertex {
        params: params.to_vec(),
        value: value(params),
    };
    for iteration in 1..=4000 {
        sort(&mut simplex);
        let best = &simplex[0];
        let f_spread = simplex
            .iter()
            .map(|v| v.value - best.value)
            .fold(0.0f64, f64::max);
        let x_spread = simplex
            .iter()
            .map(|v| {
                v.params
                    .iter()
                    .zip(&best.params)
                    .map(|(&a, &b)| (a - b).abs())
                    .fold(0.0f64, f64::max)
            })
            .fold(0.0f64, f64::max);
        if f_spread <= 1e-12 && x_spread <= 1e-10 {
            return Some((best.params.clone(), best.value, iteration - 1));
        }
        let centroid: Vec<f64> = (0..dim)
            .map(|j| total(simplex[..dim].iter().map(|v| v.params[j])) / dim as f64)
            .collect();
        let worst = simplex[dim].params.clone();
        let reflected: Vec<f64> = (0..dim)
            .map(|j| centroid[j] + (centroid[j] - worst[j]))
            .collect();
        let fr = eval_at(&reflected);
        if fr.value < simplex[0].value {
            let expanded: Vec<f64> = (0..dim)
                .map(|j| centroid[j] + 2.0 * (reflected[j] - centroid[j]))
                .collect();
            let fe = eval_at(&expanded);
            simplex[dim] = if fe.value < fr.value { fe } else { fr };
        } else if fr.value < simplex[dim - 1].value {
            simplex[dim] = fr;
        } else {
            let contracted: Vec<f64> = if fr.value < simplex[dim].value {
                (0..dim)
                    .map(|j| centroid[j] + 0.5 * (reflected[j] - centroid[j]))
                    .collect()
            } else {
                (0..dim)
                    .map(|j| centroid[j] + 0.5 * (worst[j] - centroid[j]))
                    .collect()
            };
            let fc = eval_at(&contracted);
            let threshold = if fr.value < simplex[dim].value {
                fr.value
            } else {
                simplex[dim].value
            };
            if fc.value <= threshold {
                simplex[dim] = fc;
            } else {
                let anchor = simplex[0].params.clone();
                for vertex in simplex.iter_mut().skip(1) {
                    for j in 0..dim {
                        vertex.params[j] = anchor[j] + 0.5 * (vertex.params[j] - anchor[j]);
                    }
                    vertex.value = value(&vertex.params);
                }
            }
        }
    }
    sort(&mut simplex);
    let best = &simplex[0];
    best.value
        .is_finite()
        .then(|| (best.params.clone(), best.value, 4000))
}

/// The relative covariance of a random intercept (and slope) from its
/// log-Cholesky parameters: one parameter without a slope, three with.
fn lambda_from(theta: &[f64], slope: bool) -> Option<Matrix> {
    if slope {
        let (a, b, c) = (theta[0], theta[1], theta[2]);
        if a > 300.0 || c > 300.0 {
            return None;
        }
        let (ea, ec) = (libm::exp(a), libm::exp(c));
        // L = [[ea, 0], [b, ec]]; Lambda = L L'.
        Some(Matrix::from_fn(2, 2, |u, v| match (u, v) {
            (0, 0) => ea * ea,
            (0, 1) | (1, 0) => ea * b,
            _ => b * b + ec * ec,
        }))
    } else {
        let t = theta[0];
        (t <= 300.0).then(|| Matrix::from_fn(1, 1, |_, _| libm::exp(t)))
    }
}

/// Fits one candidate structure: the Nelder-Mead optimum of the profile
/// criterion over the parameterisation given by `make_lambda`.
fn fit_candidate<F>(
    start: &[f64],
    make_lambda: &F,
    eval: &dyn Fn(&Matrix) -> Option<f64>,
) -> Option<(f64, Matrix, usize)>
where
    F: Fn(&[f64]) -> Option<Matrix>,
{
    let criterion = |theta: &[f64]| -> Option<f64> {
        let lam = make_lambda(theta)?;
        eval(&lam)
    };
    let (theta, value, iterations) = nelder_mead(start, &criterion)?;
    let lam = make_lambda(&theta)?;
    Some((value, lam, iterations))
}

/// Fits the linear mixed model. `codes` holds the local group index of each
/// case; `slope_col` is the column of `x` carrying the random slope.
pub fn lmm(
    x: &Matrix,
    y: &[f64],
    codes: &[usize],
    groups: usize,
    slope_col: Option<usize>,
    reml: bool,
) -> Option<Lmm> {
    let (n, p) = (y.len(), x.columns());
    if n <= p || codes.len() != n || groups == 0 {
        return None;
    }
    let mut group_rows: Vec<Vec<usize>> = vec![Vec::new(); groups];
    for (row, &code) in codes.iter().enumerate() {
        if code >= groups {
            return None;
        }
        group_rows[code].push(row);
    }
    if group_rows.iter().any(Vec::is_empty) {
        return None;
    }
    let slope = slope_col.is_some();
    let q = if slope { 2 } else { 1 };
    let eval_criterion = |lam: &Matrix| -> Option<f64> {
        profiled(x, y, &group_rows, slope_col, lam, reml).map(|out| out.criterion)
    };

    // Candidate 1: zero group variance (boundary).
    let zero = Matrix::zeros(q, q);
    let mut best: Option<(f64, Matrix, usize)> =
        eval_criterion(&zero).map(|value| (value, zero, 0));
    let better =
        |current: &Option<(f64, Matrix, usize)>, candidate: &(f64, Matrix, usize)| match current {
            Some((value, _, _)) => candidate.0 < *value - 1e-9,
            None => true,
        };
    // Candidate 2: random intercept only.
    let ri_lambda = |theta: &[f64]| -> Option<Matrix> {
        let t = theta[0];
        if t > 300.0 {
            return None;
        }
        let lam = libm::exp(t);
        Some(if slope {
            Matrix::from_fn(2, 2, |u, v| f64::from(u == v && u == 0) * lam)
        } else {
            Matrix::from_fn(1, 1, |_, _| lam)
        })
    };
    if let Some(candidate) = fit_candidate(&[0.0], &ri_lambda, &eval_criterion)
        && better(&best, &candidate)
    {
        best = Some(candidate);
    }
    // Candidate 3: random intercept and slope, unstructured.
    if slope
        && let Some(candidate) = fit_candidate(
            &[0.0, 0.0, 0.0],
            &|theta: &[f64]| lambda_from(theta, true),
            &eval_criterion,
        )
        && better(&best, &candidate)
    {
        best = Some(candidate);
    }
    let (criterion, lam, iterations) = best?;
    let fitted = profiled(x, y, &group_rows, slope_col, &lam, reml)?;
    let chol_xtx = Cholesky::new(&fitted.xtx).ok()?;
    let inv_xtx = chol_xtx.inverse().ok()?;
    let se: Vec<Option<f64>> = (0..p)
        .map(|j| {
            let var = fitted.sigma2 * inv_xtx[(j, j)];
            (var > 0.0 && var.is_finite()).then_some(var.sqrt())
        })
        .collect();
    let var_intercept = fitted.sigma2 * lam[(0, 0)];
    let var_slope = if slope {
        Some(fitted.sigma2 * lam[(1, 1)])
    } else {
        None
    };
    let corr = match var_slope {
        Some(vs) if var_intercept > 0.0 && vs > 0.0 => {
            let r = fitted.sigma2 * lam[(0, 1)] / (var_intercept.sqrt() * vs.sqrt());
            r.is_finite().then_some(r)
        }
        _ => None,
    };
    let loglik = -0.5
        * (n as f64 * libm::log(std::f64::consts::TAU)
            + n as f64 * libm::log(fitted.sigma2)
            + fitted.sum_logdet
            + fitted.rss / fitted.sigma2);
    // Conditional modes per group: Lambda Z_i' V-tilde_i^{-1} r_i.
    let mut blups: Vec<Vec<f64>> = Vec::with_capacity(groups);
    for rows in &group_rows {
        let m = rows.len();
        let v_tilde = Matrix::from_fn(m, m, |a, b| {
            let za = z_row(x, rows[a], slope_col);
            let zb = z_row(x, rows[b], slope_col);
            let quad = total((0..q).map(|u| za[u] * total((0..q).map(|v| lam[(u, v)] * zb[v]))));
            f64::from(a == b) + quad
        });
        let inv = Cholesky::new(&v_tilde).ok()?.inverse().ok()?;
        let resid: Vec<f64> = rows
            .iter()
            .map(|&r| y[r] - total((0..p).map(|j| x[(r, j)] * fitted.beta[j])))
            .collect();
        let adjusted: Vec<f64> = (0..m)
            .map(|a| total((0..m).map(|b| inv[(a, b)] * resid[b])))
            .collect();
        let zw: Vec<f64> = (0..q)
            .map(|u| {
                total((0..m).map(|a| {
                    let za = z_row(x, rows[a], slope_col);
                    za[u] * adjusted[a]
                }))
            })
            .collect();
        let blup: Vec<f64> = (0..q)
            .map(|u| total((0..q).map(|v| lam[(u, v)] * zw[v])))
            .collect();
        blups.push(blup);
    }
    Some(Lmm {
        beta: fitted.beta,
        se,
        sigma: fitted.sigma2.sqrt(),
        var_intercept,
        var_slope,
        corr,
        blups,
        criterion,
        loglik,
        iterations,
    })
}
