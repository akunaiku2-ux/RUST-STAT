//! Regression core computations: least squares, Newton maximisation for the
//! logit models, influence quantities and collinearity diagnostics.
//! Specification: `docs/literature/reg.md`.

use stat_linalg::{Cholesky, Matrix, SymmetricEigen, least_squares};
use stat_math::summation::sum;

/// Total of an iterator of numbers.
pub(crate) fn total(values: impl Iterator<Item = f64>) -> f64 {
    let collected: Vec<f64> = values.collect();
    sum(&collected)
}

/// Whether the value is a (finite or infinite) positive number, excluding NaN.
fn positive(value: f64) -> bool {
    matches!(value.partial_cmp(&0.0), Some(std::cmp::Ordering::Greater))
}

/// The stable logistic function.
fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + libm::exp(-z))
    } else {
        let e = libm::exp(z);
        e / (1.0 + e)
    }
}

/// `log(1 + exp(z))` without overflow.
fn log1pexp(z: f64) -> f64 {
    if z > 0.0 {
        z + libm::log1p(libm::exp(-z))
    } else {
        libm::log1p(libm::exp(z))
    }
}

/// Solves `matrix * x = rhs` for a symmetric positive definite matrix.
fn solve_spd(matrix: &Matrix, rhs: &[f64]) -> Option<Vec<f64>> {
    Cholesky::new(matrix).ok()?.solve(rhs).ok()
}

/// The inverse of a symmetric positive definite matrix.
fn inverse_spd(matrix: &Matrix) -> Option<Matrix> {
    Cholesky::new(matrix).ok()?.inverse().ok()
}

/// Column `j` of a matrix as a vector.
fn column_of(matrix: &Matrix, j: usize) -> Vec<f64> {
    matrix.column(j).to_vec()
}

/// Row `i` of a matrix as a vector.
pub(crate) fn row_of(matrix: &Matrix, i: usize) -> Vec<f64> {
    (0..matrix.columns()).map(|j| matrix[(i, j)]).collect()
}

/// X'WX for a diagonal weight vector.
pub(crate) fn cross_weighted(x: &Matrix, weights: &[f64]) -> Matrix {
    let p = x.columns();
    Matrix::from_fn(p, p, |i, j| {
        total((0..x.rows()).map(|r| x[(r, i)] * weights[r] * x[(r, j)]))
    })
}

/// X'v for a vector v.
pub(crate) fn cross_vector(x: &Matrix, v: &[f64]) -> Vec<f64> {
    (0..x.columns())
        .map(|j| total((0..x.rows()).map(|r| x[(r, j)] * v[r])))
        .collect()
}

/// The log-likelihood of the saturated class proportions.
fn null_loglik(counts: &[usize]) -> f64 {
    let n: f64 = total(counts.iter().map(|&c| c as f64));
    total(counts.iter().map(|&c| {
        if c == 0 {
            0.0
        } else {
            c as f64 * libm::log(c as f64 / n)
        }
    }))
}

/// One Newton maximisation: parameters, log-likelihood, information matrix at
/// the optimum, and the iteration count.
pub(crate) struct NewtonOut {
    pub(crate) params: Vec<f64>,
    pub(crate) loglik: f64,
    pub(crate) info: Matrix,
    pub(crate) iterations: usize,
}

/// Maximises a log-likelihood whose evaluation returns the value, the
/// gradient and the observed information, by Newton steps with step halving.
/// Returns `None` on a singular system, a rejected step, or no convergence.
pub(crate) fn maximise<F: Fn(&[f64]) -> Option<(f64, Vec<f64>, Matrix)>>(
    start: &[f64],
    eval: &F,
) -> Option<NewtonOut> {
    let mut params = start.to_vec();
    let (mut loglik, mut grad, mut info) = eval(&params)?;
    for iteration in 1..=100 {
        if grad.iter().all(|g| g.abs() <= 1e-10) {
            return Some(NewtonOut {
                params,
                loglik,
                info,
                iterations: iteration - 1,
            });
        }
        let step = solve_spd(&info, &grad)?;
        let mut scale = 1.0;
        let mut accepted = None;
        for _ in 0..60 {
            let candidate: Vec<f64> = params
                .iter()
                .zip(&step)
                .map(|(&value, &delta)| value + scale * delta)
                .collect();
            let bounded = candidate
                .iter()
                .all(|value| value.is_finite() && value.abs() <= 1e6);
            if bounded
                && let Some((value2, grad2, info2)) = eval(&candidate)
                && value2 >= loglik - 1e-12
            {
                accepted = Some((candidate, value2, grad2, info2));
                break;
            }
            scale *= 0.5;
        }
        let (next, value2, grad2, info2) = accepted?;
        let max_delta = params
            .iter()
            .zip(&next)
            .map(|(&a, &b)| (b - a).abs())
            .fold(0.0f64, f64::max);
        params = next;
        loglik = value2;
        grad = grad2;
        info = info2;
        if max_delta <= 1e-13 && grad.iter().all(|g| g.abs() <= 1e-8) {
            return Some(NewtonOut {
                params,
                loglik,
                info,
                iterations: iteration,
            });
        }
    }
    None
}

/// Standard errors from an information matrix, `None` per entry when the
/// inverse does not exist or a diagonal is not positive.
pub(crate) fn standard_errors(info: &Matrix) -> Option<Vec<Option<f64>>> {
    let inverse = inverse_spd(info)?;
    Some(
        (0..info.rows())
            .map(|i| {
                let variance = inverse[(i, i)];
                if variance > 0.0 && variance.is_finite() {
                    Some(variance.sqrt())
                } else {
                    None
                }
            })
            .collect(),
    )
}

/// An ordinary least squares fit.
pub struct Ols {
    /// Coefficient per column; `None` for aliased (dropped) columns.
    pub beta: Vec<Option<f64>>,
    /// Fitted values.
    pub fitted: Vec<f64>,
    /// Residuals.
    pub residuals: Vec<f64>,
    /// Rank of the design.
    pub rank: usize,
    /// Residual degrees of freedom, n - rank.
    pub df: usize,
    /// Residual sum of squares.
    pub rss: f64,
    /// Error variance estimate, `None` when df is zero.
    pub sigma2: Option<f64>,
    /// `(X'X)^-1` over kept columns (zero rows/columns for dropped ones).
    pub inverse: Matrix,
}

impl Ols {
    /// The standard error of a coefficient, when it exists.
    pub fn se(&self, j: usize) -> Option<f64> {
        let sigma2 = self.sigma2?;
        self.beta[j]?;
        let variance = sigma2 * self.inverse[(j, j)];
        if variance > 0.0 && variance.is_finite() {
            Some(variance.sqrt())
        } else {
            None
        }
    }
}

/// Fits `y` on the columns of `x` by least squares.
pub fn ols(x: &Matrix, y: &[f64]) -> Option<Ols> {
    let fit = least_squares(x, y).ok()?;
    let rss = total(fit.residuals.iter().map(|e| e * e));
    let df = x.rows() - fit.rank;
    let dropped: Vec<bool> = {
        let mut flags = vec![false; x.columns()];
        for &j in &fit.dropped {
            flags[j] = true;
        }
        flags
    };
    let beta = fit
        .coefficients
        .iter()
        .enumerate()
        .map(|(j, &value)| if dropped[j] { None } else { Some(value) })
        .collect();
    let fitted: Vec<f64> = (0..y.len()).map(|i| y[i] - fit.residuals[i]).collect();
    Some(Ols {
        beta,
        fitted,
        residuals: fit.residuals.clone(),
        rank: fit.rank,
        df,
        rss,
        sigma2: (df > 0).then_some(rss / df as f64),
        inverse: fit.inverse_cross_product.clone(),
    })
}

/// A binary logistic regression fit. The modelled event is `y == 1`.
pub struct Logit {
    /// Coefficients per column.
    pub beta: Vec<f64>,
    /// Standard errors per column.
    pub se: Vec<Option<f64>>,
    /// Fitted probabilities of the event.
    pub fitted: Vec<f64>,
    /// Maximised log-likelihood.
    pub loglik: f64,
    /// Intercept-only log-likelihood.
    pub null_loglik: f64,
    /// Newton iterations used.
    pub iterations: usize,
}

/// Fits binary logistic regression by Newton-Raphson with step halving.
pub fn logit_binary(x: &Matrix, y: &[f64]) -> Option<Logit> {
    let p = x.columns();
    let eval = |beta: &[f64]| -> Option<(f64, Vec<f64>, Matrix)> {
        let eta: Vec<f64> = (0..x.rows())
            .map(|i| total(row_of(x, i).iter().zip(beta).map(|(&xij, &b)| xij * b)))
            .collect();
        let prob: Vec<f64> = eta.iter().map(|&z| sigmoid(z)).collect();
        let loglik = total(eta.iter().zip(y).map(|(&z, &yi)| yi * z - log1pexp(z)));
        let resid: Vec<f64> = y.iter().zip(&prob).map(|(&yi, &pi)| yi - pi).collect();
        let grad = cross_vector(x, &resid);
        let weights: Vec<f64> = prob.iter().map(|&pi| pi * (1.0 - pi)).collect();
        let info = cross_weighted(x, &weights);
        (loglik.is_finite() && grad.iter().all(|g| g.is_finite())).then_some((loglik, grad, info))
    };
    let fitted_out = maximise(&vec![0.0; p], &eval)?;
    let events = y.iter().filter(|&&yi| yi == 1.0).count();
    let probs: Vec<f64> = (0..x.rows())
        .map(|i| {
            sigmoid(total(
                row_of(x, i)
                    .iter()
                    .zip(&fitted_out.params)
                    .map(|(&xij, &b)| xij * b),
            ))
        })
        .collect();
    Some(Logit {
        se: standard_errors(&fitted_out.info)?,
        beta: fitted_out.params,
        fitted: probs,
        loglik: fitted_out.loglik,
        null_loglik: null_loglik(&[y.len() - events, events]),
        iterations: fitted_out.iterations,
    })
}

/// A multinomial logistic regression fit with the first category as reference.
pub struct Multinomial {
    /// Coefficients per non-reference category, each over the columns.
    pub beta: Vec<Vec<f64>>,
    /// Standard errors matching `beta`.
    pub se: Vec<Vec<Option<f64>>>,
    /// Fitted probabilities per case over all categories.
    pub probs: Vec<Vec<f64>>,
    /// Maximised log-likelihood.
    pub loglik: f64,
    /// Class-proportions-only log-likelihood.
    pub null_loglik: f64,
    /// Newton iterations used.
    pub iterations: usize,
}

/// Fits multinomial logistic regression by Newton-Raphson with step halving.
/// `codes` are 0-based category indices below `classes`.
pub fn logit_multinomial(x: &Matrix, codes: &[usize], classes: usize) -> Option<Multinomial> {
    if classes < 2 {
        return None;
    }
    let (n, p) = (x.rows(), x.columns());
    let blocks = classes - 1;
    let eval = |params: &[f64]| -> Option<(f64, Vec<f64>, Matrix)> {
        let beta: Vec<Vec<f64>> = (0..blocks)
            .map(|a| params[a * p..(a + 1) * p].to_vec())
            .collect();
        let mut probs: Vec<Vec<f64>> = Vec::with_capacity(n);
        let mut loglik = 0.0;
        for i in 0..n {
            let row = row_of(x, i);
            let mut eta = vec![0.0];
            for block in &beta {
                eta.push(total(row.iter().zip(block).map(|(&xij, &b)| xij * b)));
            }
            let max_eta = eta.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let exps: Vec<f64> = eta.iter().map(|&z| libm::exp(z - max_eta)).collect();
            let denom = total(exps.iter().copied());
            if !positive(denom) || codes[i] >= classes {
                return None;
            }
            loglik += eta[codes[i]] - max_eta - libm::log(denom);
            probs.push(exps.iter().map(|&e| e / denom).collect());
        }
        let mut grad = vec![0.0; blocks * p];
        for a in 0..blocks {
            let resid: Vec<f64> = (0..n)
                .map(|i| if codes[i] == a + 1 { 1.0 } else { 0.0 } - probs[i][a + 1])
                .collect();
            let block_grad = cross_vector(x, &resid);
            grad[a * p..(a + 1) * p].copy_from_slice(&block_grad);
        }
        let dim = blocks * p;
        let info = Matrix::from_fn(dim, dim, |u, v| {
            let (a, r) = (u / p, u % p);
            let (b, s) = (v / p, v % p);
            total((0..n).map(|i| {
                let delta = if a == b { 1.0 } else { 0.0 };
                probs[i][a + 1] * (delta - probs[i][b + 1]) * x[(i, r)] * x[(i, s)]
            }))
        });
        (loglik.is_finite() && grad.iter().all(|g| g.is_finite())).then_some((loglik, grad, info))
    };
    let fitted_out = maximise(&vec![0.0; blocks * p], &eval)?;
    let se_flat = standard_errors(&fitted_out.info)?;
    let beta: Vec<Vec<f64>> = (0..blocks)
        .map(|a| fitted_out.params[a * p..(a + 1) * p].to_vec())
        .collect();
    let se: Vec<Vec<Option<f64>>> = (0..blocks)
        .map(|a| se_flat[a * p..(a + 1) * p].to_vec())
        .collect();
    let probs: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let row = row_of(x, i);
            let mut eta = vec![0.0];
            for block in &beta {
                eta.push(total(row.iter().zip(block).map(|(&xij, &b)| xij * b)));
            }
            let max_eta = eta.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let exps: Vec<f64> = eta.iter().map(|&z| libm::exp(z - max_eta)).collect();
            let denom = total(exps.iter().copied());
            exps.iter().map(|&e| e / denom).collect()
        })
        .collect();
    let counts: Vec<usize> = (0..classes)
        .map(|k| codes.iter().filter(|&&c| c == k).count())
        .collect();
    Some(Multinomial {
        beta,
        se,
        probs,
        loglik: fitted_out.loglik,
        null_loglik: null_loglik(&counts),
        iterations: fitted_out.iterations,
    })
}

/// An ordinal (proportional odds) logistic regression fit:
/// `logit P(Y <= j | x) = theta_j - x'b`.
pub struct Ordinal {
    /// Predictor coefficients.
    pub beta: Vec<f64>,
    /// Standard errors of the coefficients.
    pub se_beta: Vec<Option<f64>>,
    /// Increasing thresholds, one per boundary between adjacent categories.
    pub thresholds: Vec<f64>,
    /// Standard errors of the thresholds.
    pub se_thresholds: Vec<Option<f64>>,
    /// Fitted probabilities per case over all categories.
    pub probs: Vec<Vec<f64>>,
    /// Maximised log-likelihood.
    pub loglik: f64,
    /// Class-proportions-only log-likelihood.
    pub null_loglik: f64,
    /// Newton iterations used.
    pub iterations: usize,
}

/// Category probabilities of one case under the ordinal model.
fn ordinal_probs(xb: f64, thresholds: &[f64]) -> Vec<f64> {
    let mut gamma: Vec<f64> = thresholds.iter().map(|&t| sigmoid(t - xb)).collect();
    gamma.push(1.0);
    let mut probs = Vec::with_capacity(thresholds.len() + 1);
    let mut previous = 0.0;
    for &g in &gamma {
        probs.push(g - previous);
        previous = g;
    }
    probs
}

/// Fits proportional-odds logistic regression by Newton-Raphson with step
/// halving. `codes` are 0-based ordered category indices below `classes`;
/// every category must occur.
pub fn ordinal_logit(x: &Matrix, codes: &[usize], classes: usize) -> Option<Ordinal> {
    if classes < 3 {
        return None;
    }
    let (n, p) = (x.rows(), x.columns());
    let cuts = classes - 1;
    let dim = p + cuts;
    let eval = |params: &[f64]| -> Option<(f64, Vec<f64>, Matrix)> {
        let beta = &params[..p];
        let thresholds = &params[p..];
        if thresholds
            .windows(2)
            .any(|pair| !positive(pair[1] - pair[0]))
        {
            return None;
        }
        let mut grad = vec![0.0; dim];
        let mut info_flat = vec![0.0; dim * dim];
        let mut loglik = 0.0;
        for (i, &c) in codes.iter().enumerate() {
            let row = row_of(x, i);
            let xb = total(row.iter().zip(beta.iter()).map(|(&xij, &b)| xij * b));
            let gamma: Vec<f64> = thresholds.iter().map(|&t| sigmoid(t - xb)).collect();
            if c >= classes {
                return None;
            }
            let lower = if c == 0 { 0.0 } else { gamma[c - 1] };
            let upper = if c == classes - 1 { 1.0 } else { gamma[c] };
            let pi = upper - lower;
            if !positive(pi) || !pi.is_finite() {
                return None;
            }
            loglik += libm::log(pi);
            // Contribution of the (at most two) neighbouring thresholds.
            let mut bounds: Vec<(usize, f64, f64, f64)> = Vec::new(); // (threshold, gamma, w, s)
            if c > 0 {
                let g = gamma[c - 1];
                let w = g * (1.0 - g);
                bounds.push((c - 1, g, w, -w / pi));
            }
            if c < classes - 1 {
                let g = gamma[c];
                let w = g * (1.0 - g);
                bounds.push((c, g, w, w / pi));
            }
            for &(j, _, _, s) in &bounds {
                grad[p + j] += s;
                for r in 0..p {
                    grad[r] -= s * row[r];
                }
            }
            for &(j, gj, wj, sj) in &bounds {
                for &(l, gl, wl, sl) in &bounds {
                    let d2 = if j != l {
                        0.0
                    } else if j == c {
                        wj * (1.0 - 2.0 * gj)
                    } else {
                        -wl * (1.0 - 2.0 * gl)
                    };
                    let h = d2 / pi - sj * sl;
                    if h == 0.0 {
                        continue;
                    }
                    // A_j has 1 at the threshold position and -x at the betas.
                    let mut aj: Vec<(usize, f64)> = vec![(p + j, 1.0)];
                    let mut al: Vec<(usize, f64)> = vec![(p + l, 1.0)];
                    for (r, &xr) in row.iter().enumerate() {
                        aj.push((r, -xr));
                        al.push((r, -xr));
                    }
                    for &(u, au) in &aj {
                        for &(v, av) in &al {
                            info_flat[u * dim + v] -= h * au * av;
                        }
                    }
                }
            }
        }
        let info = Matrix::from_rows(dim, dim, &info_flat).ok()?;
        (loglik.is_finite() && grad.iter().all(|g| g.is_finite())).then_some((loglik, grad, info))
    };
    // Starting thresholds from the empirical cumulative proportions.
    let mut start = vec![0.0; dim];
    let counts: Vec<usize> = (0..classes)
        .map(|k| codes.iter().filter(|&&c| c == k).count())
        .collect();
    let mut cumulative = 0usize;
    for j in 0..cuts {
        cumulative += counts[j];
        let share = cumulative as f64 / n as f64;
        if share <= 0.0 || share >= 1.0 {
            return None;
        }
        start[p + j] = libm::log(share / (1.0 - share));
    }
    let fitted_out = maximise(&start, &eval)?;
    let se_flat = standard_errors(&fitted_out.info)?;
    let beta: Vec<f64> = fitted_out.params[..p].to_vec();
    let thresholds: Vec<f64> = fitted_out.params[p..].to_vec();
    let probs: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let row = row_of(x, i);
            let xb = total(row.iter().zip(&beta).map(|(&xij, &b)| xij * b));
            ordinal_probs(xb, &thresholds)
        })
        .collect();
    Some(Ordinal {
        se_beta: se_flat[..p].to_vec(),
        se_thresholds: se_flat[p..].to_vec(),
        beta,
        thresholds,
        probs,
        loglik: fitted_out.loglik,
        null_loglik: null_loglik(&counts),
        iterations: fitted_out.iterations,
    })
}

/// Influence quantities of one case of an OLS fit.
pub struct Influence {
    /// Hat value h_i.
    pub leverage: f64,
    /// Externally Studentized residual, when defined.
    pub studentized: Option<f64>,
    /// Internally standardized residual, when defined.
    pub standardized: Option<f64>,
    /// Cook's distance, when defined.
    pub cooks: Option<f64>,
}

/// The influence quantities of every case of an OLS fit.
pub fn influence(x: &Matrix, fit: &Ols) -> Vec<Influence> {
    let p = fit.rank as f64;
    (0..x.rows())
        .map(|i| {
            let row = row_of(x, i);
            let leverage = total(row.iter().enumerate().map(|(a, &xa)| {
                xa * total(
                    row.iter()
                        .enumerate()
                        .map(|(b, &xb)| fit.inverse[(a, b)] * xb),
                )
            }));
            let e = fit.residuals[i];
            let rest = 1.0 - leverage;
            let (studentized, standardized, cooks) = match fit.sigma2 {
                None => (None, None, None),
                Some(sigma2) if rest > 1e-12 => {
                    let standardized = Some(e / (sigma2.sqrt() * rest.sqrt()));
                    let studentized = if fit.df >= 2 {
                        let s_deleted2 =
                            (fit.df as f64 * sigma2 - e * e / rest) / (fit.df as f64 - 1.0);
                        if s_deleted2 > 0.0 {
                            Some(e / (s_deleted2.sqrt() * rest.sqrt()))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    let cooks = standardized.map(|r| r * r / p * leverage / rest);
                    (studentized, standardized, cooks)
                }
                Some(_) => (None, None, None),
            };
            Influence {
                leverage,
                studentized,
                standardized,
                cooks,
            }
        })
        .collect()
}

/// One predictor's collinearity quantities.
pub struct Collinearity {
    /// Variance inflation factor, when finite.
    pub vif: Option<f64>,
    /// Tolerance 1 - R^2 of the auxiliary regression.
    pub tolerance: f64,
    /// R-squared of the auxiliary regression.
    pub r_squared: f64,
}

/// Variance inflation factors of the columns of `x` (predictors only, no
/// intercept column), from auxiliary regressions with intercept.
pub fn collinearity(x: &Matrix) -> Vec<Collinearity> {
    let p = x.columns();
    (0..p)
        .map(|j| {
            let target = column_of(x, j);
            let mean = total(target.iter().copied()) / target.len() as f64;
            let tss = total(target.iter().map(|&v| (v - mean) * (v - mean)));
            if !positive(tss) {
                return Collinearity {
                    vif: None,
                    tolerance: 0.0,
                    r_squared: f64::NAN,
                };
            }
            let others: Vec<usize> = (0..p).filter(|&k| k != j).collect();
            let width = others.len() + 1;
            let mut data: Vec<f64> = Vec::with_capacity(x.rows() * width);
            data.extend((0..x.rows()).map(|_| 1.0));
            for &k in &others {
                data.extend(column_of(x, k));
            }
            let aux = match Matrix::from_columns(x.rows(), width, data)
                .ok()
                .and_then(|m| least_squares(&m, &target).ok())
            {
                Some(fit) => fit,
                None => {
                    return Collinearity {
                        vif: None,
                        tolerance: 0.0,
                        r_squared: f64::NAN,
                    };
                }
            };
            let rss = total(aux.residuals.iter().map(|e| e * e));
            let r_squared = (1.0 - rss / tss).clamp(0.0, 1.0);
            let tolerance = (1.0 - r_squared).max(0.0);
            Collinearity {
                vif: (tolerance > 1e-12).then_some(1.0 / tolerance),
                tolerance,
                r_squared,
            }
        })
        .collect()
}

/// Condition diagnostics of the predictor columns.
pub struct Condition {
    /// Eigenvalues in decreasing order.
    pub eigenvalues: Vec<f64>,
    /// Condition index of every component: the square root of the largest
    /// eigenvalue over the component's eigenvalue.
    pub indices: Vec<f64>,
    /// Variance decomposition proportions per component and column.
    pub proportions: Vec<Vec<f64>>,
}

/// The condition diagnostics of the centred, unit-length scaled columns of
/// `x`. `None` when a column is constant.
pub fn condition(x: &Matrix) -> Option<Condition> {
    let p = x.columns();
    let mut scaled: Vec<Vec<f64>> = Vec::with_capacity(p);
    for j in 0..p {
        let column = column_of(x, j);
        let mean = total(column.iter().copied()) / column.len() as f64;
        let centred: Vec<f64> = column.iter().map(|&v| v - mean).collect();
        let rss = total(centred.iter().map(|v| v * v));
        if !positive(rss) || !rss.is_finite() {
            return None;
        }
        let scale = rss.sqrt();
        scaled.push(centred.iter().map(|v| v / scale).collect());
    }
    let cross = Matrix::from_fn(p, p, |a, b| {
        total(scaled[a].iter().zip(&scaled[b]).map(|(&u, &v)| u * v))
    });
    let eigen = SymmetricEigen::new(&cross).ok()?;
    let mut order: Vec<usize> = (0..p).collect();
    order.sort_by(|&a, &b| {
        eigen.values[b]
            .partial_cmp(&eigen.values[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let eigenvalues: Vec<f64> = order.iter().map(|&j| eigen.values[j]).collect();
    let largest = eigenvalues.first().copied().unwrap_or(0.0);
    let indices: Vec<f64> = eigenvalues
        .iter()
        .map(|&lambda| {
            if lambda > 0.0 && largest > 0.0 {
                (largest / lambda).sqrt()
            } else {
                f64::NAN
            }
        })
        .collect();
    let proportions: Vec<Vec<f64>> = order
        .iter()
        .map(|&j| {
            let lambda = eigen.values[j];
            if !positive(lambda) {
                return vec![f64::NAN; p];
            }
            let vector = eigen.vectors.column(j);
            let parts: Vec<f64> = vector.iter().map(|&v| v * v / lambda).collect();
            let denom = total(parts.iter().copied());
            if denom > 0.0 {
                parts.iter().map(|&part| part / denom).collect()
            } else {
                vec![f64::NAN; p]
            }
        })
        .collect();
    Some(Condition {
        eigenvalues,
        indices,
        proportions,
    })
}
