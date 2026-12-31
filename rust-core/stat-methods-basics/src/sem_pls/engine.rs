//! PLS path-modelling engine: splitmix64 RNG, the path-weighted
//! PLS algorithm (Mode A/B outer estimation), reliability
//! coefficients, PLSc attenuation correction, total effects,
//! causal-path enumeration, k-fold prediction helpers and the
//! Gaussian copula rank transform and NCA ceiling helpers. These mirror the numpy
//! implementation documented in `docs/literature/sem-pls.md`.

/// Splitmix64 generator; identical stream to the reference
/// (numpy uint64) implementation used for the anchors.
pub struct Rng {
    x: u64,
}

impl Rng {
    pub fn new(seed: i64) -> Self {
        Rng { x: seed as u64 }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.x = self.x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn rand01(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }

    pub fn randbelow(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        let j = (self.rand01() * n as f64) as usize;
        if j >= n { n - 1 } else { j }
    }

    pub fn shuffle(&mut self, idx: &mut [usize]) {
        if idx.len() < 2 {
            return;
        }
        for i in (1..idx.len()).rev() {
            let j = self.randbelow(i + 1);
            idx.swap(i, j);
        }
    }

    pub fn resample_idx(&mut self, n: usize) -> Vec<usize> {
        (0..n).map(|_| self.randbelow(n)).collect()
    }
}

pub fn mean_sd(values: &[f64]) -> (f64, f64) {
    let n = values.len();
    if n == 0 {
        return (0.0, 0.0);
    }
    let m = values.iter().sum::<f64>() / n as f64;
    if n < 2 {
        return (m, 0.0);
    }
    let v = values.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1) as f64;
    (m, if v >= 0.0 { v.sqrt() } else { 0.0 })
}

pub fn corr(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    if n < 2 {
        return 0.0;
    }
    let (ma, sa) = mean_sd(&a[..n]);
    let (mb, sb) = mean_sd(&b[..n]);
    if sa <= 0.0 || sb <= 0.0 || !sa.is_finite() || !sb.is_finite() {
        return 0.0;
    }
    let c: f64 = a[..n]
        .iter()
        .zip(b[..n].iter())
        .map(|(x, y)| (x - ma) * (y - mb))
        .sum::<f64>()
        / (n - 1) as f64;
    let r = c / (sa * sb);
    if r.is_finite() { r } else { 0.0 }
}

/// Standardize columns (mean 0, sample sd 1); constant columns
/// become zeros. Returns (standardized, means, sds).
pub fn standardize_cols(cols: &[Vec<f64>]) -> (Vec<Vec<f64>>, Vec<f64>, Vec<f64>) {
    let mut zs = Vec::with_capacity(cols.len());
    let mut means = Vec::with_capacity(cols.len());
    let mut sds = Vec::with_capacity(cols.len());
    for c in cols {
        let (m, s) = mean_sd(c);
        means.push(m);
        sds.push(s);
        if s > 0.0 {
            zs.push(c.iter().map(|x| (x - m) / s).collect());
        } else {
            zs.push(vec![0.0; c.len()]);
        }
    }
    (zs, means, sds)
}

/// Gaussian elimination with partial pivoting; `None` when a
/// pivot vanishes.
pub fn solve_lin(a_in: &[Vec<f64>], b_in: &[f64]) -> Option<Vec<f64>> {
    let n = b_in.len();
    if n == 0 || a_in.len() != n {
        return None;
    }
    let mut a: Vec<Vec<f64>> = a_in.to_vec();
    let mut b: Vec<f64> = b_in.to_vec();
    for col in 0..n {
        let mut piv = col;
        let mut best = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            let v = row[col].abs();
            if v > best {
                best = v;
                piv = r;
            }
        }
        if !matches!(best.partial_cmp(&1e-13), Some(core::cmp::Ordering::Greater)) {
            return None;
        }
        if piv != col {
            a.swap(col, piv);
            b.swap(col, piv);
        }
        let d = a[col][col];
        for r in (col + 1)..n {
            let f = a[r][col] / d;
            if f != 0.0 {
                for c in col..n {
                    a[r][c] -= f * a[col][c];
                }
                b[r] -= f * b[col];
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = b[i];
        for c in (i + 1)..n {
            s -= a[i][c] * x[c];
        }
        x[i] = s / a[i][i];
    }
    if x.iter().all(|v| v.is_finite()) {
        Some(x)
    } else {
        None
    }
}

/// OLS coefficients (no intercept) of y on the given columns,
/// via the normal equations.
pub fn ols_beta(cols: &[Vec<f64>], y: &[f64]) -> Option<Vec<f64>> {
    let k = cols.len();
    if k == 0 {
        return Some(Vec::new());
    }
    let mut xtx = vec![vec![0.0; k]; k];
    let mut xty = vec![0.0; k];
    for i in 0..k {
        for j in i..k {
            let v: f64 = cols[i].iter().zip(cols[j].iter()).map(|(x, z)| x * z).sum();
            xtx[i][j] = v;
            xtx[j][i] = v;
        }
        xty[i] = cols[i].iter().zip(y.iter()).map(|(x, z)| x * z).sum();
    }
    solve_lin(&xtx, &xty)
}

/// Weighted OLS coefficients (no intercept).
pub fn wls_beta(cols: &[Vec<f64>], y: &[f64], w: &[f64]) -> Option<Vec<f64>> {
    let k = cols.len();
    if k == 0 {
        return Some(Vec::new());
    }
    let mut xtx = vec![vec![0.0; k]; k];
    let mut xty = vec![0.0; k];
    for i in 0..k {
        for j in i..k {
            let v: f64 = cols[i]
                .iter()
                .zip(cols[j].iter())
                .zip(w.iter())
                .map(|((x, z), wi)| wi * x * z)
                .sum();
            xtx[i][j] = v;
            xtx[j][i] = v;
        }
        xty[i] = cols[i]
            .iter()
            .zip(y.iter())
            .zip(w.iter())
            .map(|((x, z), wi)| wi * x * z)
            .sum();
    }
    solve_lin(&xtx, &xty)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OuterMode {
    A,
    B,
}

/// One PLS fit: standardized scores, outer weights and loadings,
/// path coefficients `beta[to][from]`, R-squared per construct,
/// and the training moments needed for out-of-sample prediction.
pub struct Fit {
    pub scores: Vec<Vec<f64>>,
    pub weights: Vec<Vec<f64>>,
    pub loadings: Vec<Vec<f64>>,
    pub beta: Vec<Vec<Option<f64>>>,
    pub r2: Vec<Option<f64>>,
    pub converged: bool,
    pub n: usize,
    pub means: Vec<Vec<f64>>,
    pub sds: Vec<Vec<f64>>,
    pub std_blocks: Vec<Vec<Vec<f64>>>,
    pub score_raw_mean: Vec<f64>,
    pub score_raw_sd: Vec<f64>,
}

fn raw_scores(std_blocks: &[Vec<Vec<f64>>], weights: &[Vec<f64>], n: usize) -> Vec<Vec<f64>> {
    std_blocks
        .iter()
        .enumerate()
        .map(|(j, blk)| {
            let mut s = vec![0.0; n];
            for (k, col) in blk.iter().enumerate() {
                let w = weights[j][k];
                for (i, v) in col.iter().enumerate() {
                    s[i] += w * v;
                }
            }
            s
        })
        .collect()
}

fn standardize_vec(s: &[f64]) -> Vec<f64> {
    let (m, sd) = mean_sd(s);
    if sd > 0.0 {
        s.iter().map(|x| (x - m) / sd).collect()
    } else {
        s.to_vec()
    }
}

/// Path-weighted PLS fit. `blocks[j]` holds the raw indicator
/// columns of construct j; every column has length n.
pub fn pls_fit(blocks: &[Vec<Vec<f64>>], modes: &[OuterMode], paths: &[(usize, usize)]) -> Fit {
    let j_count = blocks.len();
    let n = blocks.first().and_then(|b| b.first()).map_or(0, Vec::len);
    let mut std_blocks: Vec<Vec<Vec<f64>>> = Vec::with_capacity(j_count);
    let mut means: Vec<Vec<f64>> = Vec::with_capacity(j_count);
    let mut sds: Vec<Vec<f64>> = Vec::with_capacity(j_count);
    for blk in blocks {
        let (zs, ms, ss) = standardize_cols(blk);
        std_blocks.push(zs);
        means.push(ms);
        sds.push(ss);
    }
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); j_count];
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); j_count];
    for &(f, t) in paths {
        if f < j_count && t < j_count {
            preds[t].push(f);
            succs[f].push(t);
        }
    }
    let mut weights: Vec<Vec<f64>> = blocks.iter().map(|b| vec![1.0; b.len()]).collect();
    let mut converged = false;
    if n >= 2 && j_count > 0 {
        for _ in 0..1000 {
            let raw = raw_scores(&std_blocks, &weights, n);
            let scores: Vec<Vec<f64>> = raw.iter().map(|s| standardize_vec(s)).collect();
            // inner proxies, path weighting scheme
            let mut inner: Vec<Vec<f64>> = Vec::with_capacity(j_count);
            for j in 0..j_count {
                let mut z = vec![0.0; n];
                if !preds[j].is_empty() {
                    let pcols: Vec<Vec<f64>> =
                        preds[j].iter().map(|&k| scores[k].clone()).collect();
                    let b = ols_beta(&pcols, &scores[j]);
                    let coefs: Vec<f64> = match b {
                        Some(v) => v,
                        None => preds[j]
                            .iter()
                            .map(|&k| corr(&scores[j], &scores[k]))
                            .collect(),
                    };
                    for (ii, &k) in preds[j].iter().enumerate() {
                        let c = coefs[ii];
                        for i in 0..n {
                            z[i] += c * scores[k][i];
                        }
                    }
                }
                for &k in &succs[j] {
                    let c = corr(&scores[j], &scores[k]);
                    for i in 0..n {
                        z[i] += c * scores[k][i];
                    }
                }
                if preds[j].is_empty() && succs[j].is_empty() {
                    z = scores[j].clone();
                }
                inner.push(standardize_vec(&z));
            }
            // outer weights
            let mut new_weights: Vec<Vec<f64>> = Vec::with_capacity(j_count);
            let mut maxdiff = 0.0f64;
            for j in 0..j_count {
                let blk = &std_blocks[j];
                if blk.is_empty() {
                    new_weights.push(Vec::new());
                    continue;
                }
                let w_new: Vec<f64> = if modes[j] == OuterMode::A {
                    blk.iter()
                        .map(|col| {
                            col.iter()
                                .zip(inner[j].iter())
                                .map(|(x, z)| x * z)
                                .sum::<f64>()
                                / (n - 1) as f64
                        })
                        .collect()
                } else {
                    match ols_beta(blk, &inner[j]) {
                        Some(v) => v,
                        None => weights[j].clone(),
                    }
                };
                // sign alignment with the current score
                let mut s_new = vec![0.0; n];
                for (k, col) in blk.iter().enumerate() {
                    for (i, v) in col.iter().enumerate() {
                        s_new[i] += w_new[k] * v;
                    }
                }
                let flipped: Vec<f64> = if corr(&s_new, &scores[j]) < 0.0 {
                    w_new.iter().map(|v| -v).collect()
                } else {
                    w_new
                };
                for (a, b) in flipped.iter().zip(weights[j].iter()) {
                    let d = (a - b).abs();
                    if d > maxdiff {
                        maxdiff = d;
                    }
                }
                new_weights.push(flipped);
            }
            weights = new_weights;
            if maxdiff < 1e-10 {
                converged = true;
                break;
            }
        }
    }
    let raw_final = raw_scores(&std_blocks, &weights, n);
    let scores: Vec<Vec<f64>> = raw_final.iter().map(|s| standardize_vec(s)).collect();
    let mut score_raw_mean = Vec::with_capacity(j_count);
    let mut score_raw_sd = Vec::with_capacity(j_count);
    for r in &raw_final {
        let (m, s) = mean_sd(r);
        score_raw_mean.push(m);
        score_raw_sd.push(s);
    }
    let mut loadings: Vec<Vec<f64>> = Vec::with_capacity(j_count);
    for j in 0..j_count {
        let mut row = Vec::with_capacity(std_blocks[j].len());
        for col in &std_blocks[j] {
            let (_, sd) = mean_sd(col);
            if sd > 0.0 {
                row.push(corr(col, &scores[j]));
            } else {
                row.push(0.0);
            }
        }
        loadings.push(row);
    }
    let mut beta: Vec<Vec<Option<f64>>> = vec![vec![None; j_count]; j_count];
    let mut r2: Vec<Option<f64>> = vec![None; j_count];
    for j in 0..j_count {
        if !preds[j].is_empty() {
            let pcols: Vec<Vec<f64>> = preds[j].iter().map(|&k| scores[k].clone()).collect();
            if let Some(b) = ols_beta(&pcols, &scores[j]) {
                for (ii, &k) in preds[j].iter().enumerate() {
                    beta[j][k] = Some(b[ii]);
                }
                let (mj, _) = mean_sd(&scores[j]);
                let mut ss_res = 0.0;
                let mut ss_tot = 0.0;
                for i in 0..n {
                    let fit_i: f64 = preds[j]
                        .iter()
                        .enumerate()
                        .map(|(ii, &k)| b[ii] * scores[k][i])
                        .sum();
                    let e = scores[j][i] - fit_i;
                    ss_res += e * e;
                    let d = scores[j][i] - mj;
                    ss_tot += d * d;
                }
                if ss_tot > 0.0 {
                    r2[j] = Some(1.0 - ss_res / ss_tot);
                }
            }
        }
    }
    Fit {
        scores,
        weights,
        loadings,
        beta,
        r2,
        converged,
        n,
        means,
        sds,
        std_blocks,
        score_raw_mean,
        score_raw_sd,
    }
}

/// Measurement-model reliability of one reflective construct.
pub struct Reliability {
    pub alpha: Option<f64>,
    pub rho_c: Option<f64>,
    pub ave: Option<f64>,
    pub rho_a: Option<f64>,
}

pub fn reliability(fit: &Fit, modes: &[OuterMode]) -> Vec<Reliability> {
    let mut out = Vec::with_capacity(modes.len());
    for j in 0..modes.len() {
        let lam = &fit.loadings[j];
        if modes[j] != OuterMode::A || lam.is_empty() {
            out.push(Reliability {
                alpha: None,
                rho_c: None,
                ave: None,
                rho_a: None,
            });
            continue;
        }
        let k = lam.len();
        let lam2: f64 = lam.iter().map(|v| v * v).sum();
        let ave = lam2 / k as f64;
        let slam: f64 = lam.iter().sum();
        let denom_rc = slam * slam + (k as f64 - lam2);
        let rho_c = if denom_rc != 0.0 {
            Some(slam * slam / denom_rc)
        } else {
            None
        };
        let (alpha, rho_a) = if k > 1 {
            // indicator correlation matrix from standardized columns
            let cols = &fit.std_blocks[j];
            let mut total_var = 0.0;
            for a in cols {
                for b in cols {
                    total_var += corr(a, b);
                }
            }
            let alpha = if total_var != 0.0 {
                Some((k as f64 / (k - 1) as f64) * (1.0 - k as f64 / total_var))
            } else {
                None
            };
            let w = &fit.weights[j];
            let ww1: f64 = w.iter().map(|v| v * v).sum();
            let mut off = 0.0;
            let mut tot = 0.0;
            for (ii, wi) in w.iter().enumerate() {
                for (jj, wj) in w.iter().enumerate() {
                    let s_ij = corr(&cols[ii], &cols[jj]);
                    tot += wi * wj * s_ij;
                    if ii != jj {
                        off += wi * wj * s_ij;
                    }
                }
            }
            let sum_w4: f64 = w.iter().map(|v| v * v * v * v).sum();
            let denom = tot * (ww1 * ww1 - sum_w4);
            let rho_a = if denom != 0.0 {
                Some(ww1 * ww1 * off / denom)
            } else {
                None
            };
            (alpha, rho_a)
        } else {
            (None, None)
        };
        out.push(Reliability {
            alpha,
            rho_c,
            ave: Some(ave),
            rho_a,
        });
    }
    out
}

/// Reliability used for attenuation correction (formative and
/// composite constructs count as perfectly reliable).
pub fn rho_used(modes: &[OuterMode], rel: &[Reliability]) -> Vec<f64> {
    (0..modes.len())
        .map(|j| {
            if modes[j] == OuterMode::A {
                match rel[j].rho_a {
                    Some(v) => v.clamp(1e-12, 1.0),
                    None => 1.0,
                }
            } else {
                1.0
            }
        })
        .collect()
}

/// Attenuation-corrected construct correlation matrix (PLSc).
pub fn corrected_correlations(fit: &Fit, rho: &[f64]) -> Vec<Vec<f64>> {
    let j_count = fit.scores.len();
    let mut rc: Vec<Vec<f64>> = vec![vec![0.0; j_count]; j_count];
    for a in 0..j_count {
        rc[a][a] = 1.0;
        for b in (a + 1)..j_count {
            let r = corr(&fit.scores[a], &fit.scores[b]);
            let d = (rho[a] * rho[b]).sqrt();
            let v = if d > 0.0 { (r / d).clamp(-1.0, 1.0) } else { r };
            rc[a][b] = v;
            rc[b][a] = v;
        }
    }
    rc
}

/// PLSc path coefficients from corrected correlations.
pub fn plsc_betas(
    rc: &[Vec<f64>],
    paths: &[(usize, usize)],
    j_count: usize,
) -> Vec<Vec<Option<f64>>> {
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); j_count];
    for &(f, t) in paths {
        if f < j_count && t < j_count {
            preds[t].push(f);
        }
    }
    let mut beta: Vec<Vec<Option<f64>>> = vec![vec![None; j_count]; j_count];
    for j in 0..j_count {
        if preds[j].is_empty() {
            continue;
        }
        let p = &preds[j];
        let rpp: Vec<Vec<f64>> = p
            .iter()
            .map(|&a| p.iter().map(|&b| rc[a][b]).collect())
            .collect();
        let rpy: Vec<f64> = p.iter().map(|&a| rc[a][j]).collect();
        if let Some(b) = solve_lin(&rpp, &rpy) {
            for (ii, &f) in p.iter().enumerate() {
                beta[j][f] = Some(b[ii]);
            }
        }
    }
    beta
}

fn adjacency(beta: &[Vec<Option<f64>>]) -> Vec<Vec<(usize, f64)>> {
    let j_count = beta.len();
    let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); j_count];
    for (t, row) in beta.iter().enumerate() {
        for (f, w) in row.iter().enumerate() {
            if let Some(w) = w {
                adj[f].push((t, *w));
            }
        }
    }
    adj
}

/// Total effects `te[from][to]`: sums of path products over all
/// simple directed paths.
pub fn total_effects(beta: &[Vec<Option<f64>>]) -> Vec<Vec<f64>> {
    let j_count = beta.len();
    let adj = adjacency(beta);
    let mut te = vec![vec![0.0; j_count]; j_count];
    fn dfs(
        adj: &[Vec<(usize, f64)>],
        src: usize,
        cur: usize,
        val: f64,
        visited: &mut Vec<bool>,
        te: &mut Vec<Vec<f64>>,
    ) {
        for &(nxt, w) in &adj[cur] {
            if visited[nxt] {
                continue;
            }
            let nv = val * w;
            te[src][nxt] += nv;
            visited[nxt] = true;
            dfs(adj, src, nxt, nv, visited, te);
            visited[nxt] = false;
        }
    }
    for s in 0..j_count {
        let mut visited = vec![false; j_count];
        visited[s] = true;
        dfs(&adj, s, s, 1.0, &mut visited, &mut te);
    }
    te
}

/// All simple directed paths from `src` to `dst` (at least one
/// edge), as (node list, product of coefficients), in DFS order.
pub fn all_paths(beta: &[Vec<Option<f64>>], src: usize, dst: usize) -> Vec<(Vec<usize>, f64)> {
    let j_count = beta.len();
    let adj = adjacency(beta);
    let mut out: Vec<(Vec<usize>, f64)> = Vec::new();
    fn dfs(
        adj: &[Vec<(usize, f64)>],
        dst: usize,
        cur: usize,
        path: &mut Vec<usize>,
        prod: f64,
        visited: &mut Vec<bool>,
        out: &mut Vec<(Vec<usize>, f64)>,
    ) {
        if cur == dst && path.len() >= 2 {
            out.push((path.clone(), prod));
            return;
        }
        for &(nxt, w) in &adj[cur] {
            if visited[nxt] {
                continue;
            }
            visited[nxt] = true;
            path.push(nxt);
            dfs(adj, dst, nxt, path, prod * w, visited, out);
            path.pop();
            visited[nxt] = false;
        }
    }
    let mut visited = vec![false; j_count];
    visited[src] = true;
    let mut path = vec![src];
    dfs(&adj, dst, src, &mut path, 1.0, &mut visited, &mut out);
    out
}

/// Acklam's inverse normal CDF approximation.
pub fn norm_ppf(p: f64) -> f64 {
    if !matches!(p.partial_cmp(&0.0), Some(core::cmp::Ordering::Greater)) {
        return f64::NEG_INFINITY;
    }
    if !matches!(p.partial_cmp(&1.0), Some(core::cmp::Ordering::Less)) {
        return f64::INFINITY;
    }
    const A: [f64; 6] = [
        -3.969683028665376e+01,
        2.209460984245205e+02,
        -2.759285984469534e+02,
        1.383_577_518_672_69e2,
        -3.066479806614716e+01,
        2.506628277459239e+00,
    ];
    const B: [f64; 5] = [
        -5.447609879822406e+01,
        1.615858368580409e+02,
        -1.556989798598866e+02,
        6.680131188771972e+01,
        -1.328068155288572e+01,
    ];
    const C: [f64; 6] = [
        -7.784894002430293e-03,
        -3.223964580411365e-01,
        -2.400758277161838e+00,
        -2.549732539343734e+00,
        4.374664141464968e+00,
        2.938163982698783e+00,
    ];
    const D: [f64; 4] = [
        7.784695709041462e-03,
        3.224671290700398e-01,
        2.445134137142996e+00,
        3.754408661907416e+00,
    ];
    let p_low = 0.02425;
    let p_high = 1.0 - p_low;
    let x = if p < p_low {
        let q = (-2.0 * libm::log(p)).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= p_high {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * libm::log(1.0 - p)).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    // One Halley refinement step drives the Acklam approximation to
    // near machine precision; the Gaussian copula transform needs it
    // because the copula term is highly collinear with the score.
    let e = 0.5 * (1.0 + libm::erf(x / core::f64::consts::SQRT_2)) - p;
    let u = e * (2.0 * core::f64::consts::PI).sqrt() * libm::exp(x * x / 2.0);
    x - u / (1.0 + x * u / 2.0)
}

/// Gaussian copula transform: Phi^-1(rank / (n + 1)) with
/// average ranks for ties.
pub fn copula_term(values: &[f64]) -> Vec<f64> {
    let n = values.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        values[a]
            .partial_cmp(&values[b])
            .unwrap_or(core::cmp::Ordering::Equal)
    });
    let mut ranks = vec![0.0; n];
    let mut i = 0;
    while i < n {
        let mut j = i;
        while j + 1 < n && values[order[j + 1]] == values[order[i]] {
            j += 1;
        }
        let avg = (i + j) as f64 / 2.0 + 1.0;
        for k in i..=j {
            ranks[order[k]] = avg;
        }
        i = j + 1;
    }
    ranks
        .iter()
        .map(|r| norm_ppf(r / (n as f64 + 1.0)))
        .collect()
}

/// Linear-interpolated (type 7) quantile of a sorted slice.
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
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

/// K-fold row indices: shuffled order split into contiguous
/// folds whose sizes differ by at most one.
pub fn make_folds(n: usize, k: usize, seed: i64) -> Vec<Vec<usize>> {
    let mut rng = Rng::new(seed);
    let mut idx: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut idx);
    let mut folds = Vec::new();
    if k == 0 {
        return folds;
    }
    let base = n / k;
    let rem = n % k;
    let mut start = 0;
    for f in 0..k {
        let sz = base + usize::from(f < rem);
        folds.push(idx[start..start + sz].to_vec());
        start += sz;
    }
    folds
}

/// Subset of blocks restricted to the given rows.
pub fn subset_blocks(blocks: &[Vec<Vec<f64>>], rows: &[usize]) -> Vec<Vec<Vec<f64>>> {
    blocks
        .iter()
        .map(|blk| {
            blk.iter()
                .map(|col| rows.iter().map(|&i| col[i]).collect())
                .collect()
        })
        .collect()
}

/// Out-of-sample scores: test rows standardized with training
/// moments, training score moments applied, then structural
/// prediction in topological order. Returns (predicted scores
/// for endogenous constructs, proxy scores for all constructs).
pub fn predict_scores(fit: &Fit, blocks_test: &[Vec<Vec<f64>>]) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let j_count = blocks_test.len();
    let n_test = blocks_test
        .first()
        .and_then(|b| b.first())
        .map_or(0, Vec::len);
    let mut std_blocks: Vec<Vec<Vec<f64>>> = Vec::with_capacity(j_count);
    for (j, blk) in blocks_test.iter().enumerate() {
        let mut cols = Vec::with_capacity(blk.len());
        for (k, c) in blk.iter().enumerate() {
            let sd = fit.sds[j][k];
            if sd > 0.0 {
                cols.push(c.iter().map(|x| (x - fit.means[j][k]) / sd).collect());
            } else {
                cols.push(vec![0.0; c.len()]);
            }
        }
        std_blocks.push(cols);
    }
    let raw = raw_scores(&std_blocks, &fit.weights, n_test);
    let mut scores: Vec<Vec<f64>> = Vec::with_capacity(j_count);
    for j in 0..j_count {
        let m = fit.score_raw_mean[j];
        let sd = fit.score_raw_sd[j];
        if sd > 0.0 {
            scores.push(raw[j].iter().map(|x| (x - m) / sd).collect());
        } else {
            scores.push(raw[j].iter().map(|x| x - m).collect());
        }
    }
    // topological order from the estimated beta matrix
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); j_count];
    for (t, row) in fit.beta.iter().enumerate() {
        for (f, w) in row.iter().enumerate() {
            if w.is_some() {
                preds[t].push(f);
            }
        }
    }
    let mut order: Vec<usize> = Vec::new();
    let mut visited = vec![false; j_count];
    fn visit(j: usize, preds: &[Vec<usize>], visited: &mut [bool], order: &mut Vec<usize>) {
        if visited[j] {
            return;
        }
        visited[j] = true;
        for &f in &preds[j] {
            visit(f, preds, visited, order);
        }
        order.push(j);
    }
    for j in 0..j_count {
        visit(j, &preds, &mut visited, &mut order);
    }
    let mut pred_scores: Vec<Vec<f64>> = vec![Vec::new(); j_count];
    for &j in &order {
        if preds[j].is_empty() {
            pred_scores[j] = scores[j].clone();
        } else {
            let mut s = vec![0.0; n_test];
            for &f in &preds[j] {
                let b = fit.beta[j][f].unwrap_or(0.0);
                for i in 0..n_test {
                    s[i] += b * pred_scores[f][i];
                }
            }
            pred_scores[j] = s;
        }
    }
    (pred_scores, scores)
}

/// Predicted raw indicators from predicted scores.
pub fn predict_indicators(fit: &Fit, pred_scores: &[Vec<f64>]) -> Vec<Vec<Vec<f64>>> {
    let mut out: Vec<Vec<Vec<f64>>> = Vec::with_capacity(fit.loadings.len());
    for (j, row) in fit.loadings.iter().enumerate() {
        let mut cols = Vec::with_capacity(row.len());
        for (k, lam) in row.iter().enumerate() {
            let mean = fit.means[j][k];
            let sd = fit.sds[j][k];
            cols.push(pred_scores[j].iter().map(|s| mean + sd * lam * s).collect());
        }
        out.push(cols);
    }
    out
}

/// Upper-left ceiling points of the scatter `(xs, ys)`: sorting by
/// x ascending (keeping the largest y per distinct x), the points
/// whose y exceeds every y at a smaller x. These points carry the
/// CE-FDH step ceiling of necessary condition analysis.
pub fn ceiling_points(xs: &[f64], ys: &[f64]) -> Vec<(f64, f64)> {
    let mut pairs: Vec<(f64, f64)> = xs.iter().copied().zip(ys.iter().copied()).collect();
    pairs.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then_with(|| {
                a.1.partial_cmp(&b.1)
                    .unwrap_or(core::cmp::Ordering::Equal)
            })
    });
    let mut distinct: Vec<(f64, f64)> = Vec::new();
    for (x, y) in pairs {
        match distinct.last_mut() {
            Some(last) if last.0 == x => {
                if y > last.1 {
                    last.1 = y;
                }
            }
            _ => distinct.push((x, y)),
        }
    }
    let mut points: Vec<(f64, f64)> = Vec::new();
    let mut best = f64::NEG_INFINITY;
    for (x, y) in distinct {
        if y > best {
            points.push((x, y));
            best = y;
        }
    }
    points
}

fn scope_bounds(xs: &[f64], ys: &[f64]) -> (f64, f64, f64, f64) {
    let xmin = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let xmax = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let ymin = ys.iter().copied().fold(f64::INFINITY, f64::min);
    let ymax = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (xmin, xmax, ymin, ymax)
}

/// CE-FDH necessity effect size `d`: the step-ceiling zone above
/// the ceiling points divided by the scope rectangle. Returns the
/// effect and the ceiling points.
pub fn ce_fdh_effect(xs: &[f64], ys: &[f64]) -> (f64, Vec<(f64, f64)>) {
    let points = ceiling_points(xs, ys);
    let (xmin, xmax, ymin, ymax) = scope_bounds(xs, ys);
    let scope = (xmax - xmin) * (ymax - ymin);
    if !matches!(scope.partial_cmp(&0.0), Some(core::cmp::Ordering::Greater)) {
        return (0.0, points);
    }
    let mut zone = 0.0;
    for step in points.windows(2) {
        zone += (step[1].0 - step[0].0) * (ymax - step[0].1);
    }
    if let Some(last) = points.last() {
        zone += (xmax - last.0) * (ymax - last.1);
    }
    ((zone / scope).clamp(0.0, 1.0), points)
}

/// CR-FDH ceiling line: ordinary least squares of y on x through
/// the ceiling points, as `(slope, intercept)`.
pub fn cr_fdh_line(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let k = points.len();
    if k < 2 {
        return None;
    }
    let mx = points.iter().map(|p| p.0).sum::<f64>() / k as f64;
    let my = points.iter().map(|p| p.1).sum::<f64>() / k as f64;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for &(x, y) in points {
        sxx += (x - mx) * (x - mx);
        sxy += (x - mx) * (y - my);
    }
    if !matches!(sxx.partial_cmp(&0.0), Some(core::cmp::Ordering::Greater)) {
        return None;
    }
    let slope = sxy / sxx;
    Some((slope, my - slope * mx))
}

/// CR-FDH necessity effect size for a ceiling line: the area above
/// the line (clipped to the scope rectangle) divided by the scope.
pub fn cr_fdh_effect(xs: &[f64], ys: &[f64], line: (f64, f64)) -> f64 {
    let (slope, intercept) = line;
    let (xmin, xmax, ymin, ymax) = scope_bounds(xs, ys);
    let scope = (xmax - xmin) * (ymax - ymin);
    if !matches!(scope.partial_cmp(&0.0), Some(core::cmp::Ordering::Greater)) {
        return 0.0;
    }
    let clipped = |x: f64| {
        let v = slope * x + intercept;
        if v < ymin {
            ymin
        } else if v > ymax {
            ymax
        } else {
            v
        }
    };
    let mut breaks = vec![xmin, xmax];
    if slope != 0.0 {
        for level in [ymin, ymax] {
            let xb = (level - intercept) / slope;
            if xb > xmin && xb < xmax {
                breaks.push(xb);
            }
        }
    }
    breaks.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    breaks.dedup();
    let mut zone = 0.0;
    for seg in breaks.windows(2) {
        let (a, b) = (seg[0], seg[1]);
        zone += (b - a) * ((ymax - clipped(a)) + (ymax - clipped(b))) / 2.0;
    }
    (zone / scope).clamp(0.0, 1.0)
}

/// CR-FDH ceiling accuracy: percentage of points on or below the
/// ceiling line.
pub fn cr_fdh_accuracy(xs: &[f64], ys: &[f64], line: (f64, f64)) -> f64 {
    if xs.is_empty() {
        return 0.0;
    }
    let ok = xs
        .iter()
        .zip(ys.iter())
        .filter(|&(x, y)| *y <= line.0 * x + line.1)
        .count();
    100.0 * ok as f64 / xs.len() as f64
}

/// Bottleneck level of x (percent of the x scope) needed for the
/// outcome level `y_level` under the CE-FDH step ceiling through
/// `points`: the first ceiling step reaching `y_level`.
pub fn bottleneck_pct(xs: &[f64], points: &[(f64, f64)], y_level: f64) -> f64 {
    let xmin = xs.iter().copied().fold(f64::INFINITY, f64::min);
    let xmax = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !matches!(
        xmax.partial_cmp(&xmin),
        Some(core::cmp::Ordering::Greater)
    ) {
        return 0.0;
    }
    for &(px, py) in points {
        if py >= y_level {
            return (px - xmin) / (xmax - xmin) * 100.0;
        }
    }
    100.0
}
