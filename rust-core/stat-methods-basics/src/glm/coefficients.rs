//! Count GLM core computations: Poisson and negative binomial (NB2) fits by
//! Newton maximisation on the observed information.
//! Specification: `docs/literature/glm.md`.

use stat_linalg::Matrix;
use stat_math::special::{digamma, ln_gamma, trigamma};

use crate::reg::coefficients::{
    cross_vector, cross_weighted, maximise, row_of, standard_errors, total,
};

/// The fitted means of the linear predictor `x * beta`.
fn means(x: &Matrix, beta: &[f64]) -> Option<Vec<f64>> {
    let eta: Vec<f64> = (0..x.rows())
        .map(|i| total(row_of(x, i).iter().zip(beta).map(|(&xij, &b)| xij * b)))
        .collect();
    if eta.iter().any(|&e| e > 700.0) {
        return None;
    }
    Some(eta.iter().map(|&e| libm::exp(e)).collect())
}

/// The Poisson deviance of counts `y` with means `mu`.
fn poisson_deviance(y: &[f64], mu: &[f64]) -> f64 {
    2.0 * total(y.iter().zip(mu).map(|(&yi, &m)| {
        let head = if yi > 0.0 {
            yi * libm::log(yi / m)
        } else {
            0.0
        };
        head - (yi - m)
    }))
}

/// The NB2 deviance of counts `y` with means `mu` and parameter `theta`.
fn negbin_deviance(y: &[f64], mu: &[f64], theta: f64) -> f64 {
    2.0 * total(y.iter().zip(mu).map(|(&yi, &m)| {
        let head = if yi > 0.0 {
            yi * libm::log(yi / m)
        } else {
            0.0
        };
        head - (yi + theta) * libm::log((yi + theta) / (m + theta))
    }))
}

/// The Pearson chi-squared of counts `y` with means `mu` and variances `var`.
fn pearson_chi2(y: &[f64], mu: &[f64], var: &[f64]) -> f64 {
    total(
        y.iter()
            .zip(mu)
            .zip(var)
            .map(|((&yi, &m), &v)| (yi - m) * (yi - m) / v),
    )
}

/// A Poisson regression fit with log link.
pub struct Poisson {
    /// Coefficients per column.
    pub beta: Vec<f64>,
    /// Standard errors per column.
    pub se: Vec<Option<f64>>,
    /// Fitted means.
    pub fitted: Vec<f64>,
    /// Maximised log-likelihood.
    pub loglik: f64,
    /// Intercept-only (mean-only) log-likelihood.
    pub null_loglik: f64,
    /// Residual deviance.
    pub deviance: f64,
    /// Null deviance.
    pub null_deviance: f64,
    /// Pearson chi-squared.
    pub pearson_chi2: f64,
    /// Newton iterations used.
    pub iterations: usize,
}

/// Fits Poisson regression by Newton-Raphson with step halving.
pub fn poisson(x: &Matrix, y: &[f64]) -> Option<Poisson> {
    if y.is_empty() || y.iter().all(|&yi| yi == 0.0) {
        return None;
    }
    let eval = |beta: &[f64]| -> Option<(f64, Vec<f64>, Matrix)> {
        let eta: Vec<f64> = (0..x.rows())
            .map(|i| total(row_of(x, i).iter().zip(beta).map(|(&xij, &b)| xij * b)))
            .collect();
        if eta.iter().any(|&e| e > 700.0) {
            return None;
        }
        let mu: Vec<f64> = eta.iter().map(|&e| libm::exp(e)).collect();
        let loglik = total(
            eta.iter()
                .zip(y)
                .zip(&mu)
                .map(|((&e, &yi), &m)| yi * e - m - ln_gamma(yi + 1.0)),
        );
        let resid: Vec<f64> = y.iter().zip(&mu).map(|(&yi, &m)| yi - m).collect();
        let grad = cross_vector(x, &resid);
        let info = cross_weighted(x, &mu);
        (loglik.is_finite() && grad.iter().all(|g| g.is_finite())).then_some((loglik, grad, info))
    };
    let fitted_out = maximise(&vec![0.0; x.columns()], &eval)?;
    let mu = means(x, &fitted_out.params)?;
    let mean_y = total(y.iter().copied()) / y.len() as f64;
    let null_loglik = total(
        y.iter()
            .map(|&yi| yi * libm::log(mean_y) - mean_y - ln_gamma(yi + 1.0)),
    );
    let null_mu = vec![mean_y; y.len()];
    Some(Poisson {
        se: standard_errors(&fitted_out.info)?,
        beta: fitted_out.params,
        fitted: mu.clone(),
        loglik: fitted_out.loglik,
        null_loglik,
        deviance: poisson_deviance(y, &mu),
        null_deviance: poisson_deviance(y, &null_mu),
        pearson_chi2: pearson_chi2(y, &mu, &mu),
        iterations: fitted_out.iterations,
    })
}

/// A negative binomial (NB2) regression fit with log link.
pub struct NegBin {
    /// Coefficients per column.
    pub beta: Vec<f64>,
    /// Standard errors per column.
    pub se: Vec<Option<f64>>,
    /// Dispersion parameter theta (variance mu + mu^2 / theta).
    pub theta: f64,
    /// Standard error of theta on the theta scale.
    pub se_theta: Option<f64>,
    /// Fitted means.
    pub fitted: Vec<f64>,
    /// Maximised log-likelihood.
    pub loglik: f64,
    /// Intercept-only NB log-likelihood (its own theta).
    pub null_loglik: f64,
    /// Residual deviance at the fitted theta.
    pub deviance: f64,
    /// Null deviance at the fitted theta.
    pub null_deviance: f64,
    /// Pearson chi-squared with NB2 variances.
    pub pearson_chi2: f64,
    /// Newton iterations used.
    pub iterations: usize,
}

/// The joint Newton evaluation of the NB2 log-likelihood for parameters
/// `(beta, log theta)`, returning value, gradient and observed information.
fn negbin_eval(x: &Matrix, y: &[f64]) -> impl Fn(&[f64]) -> Option<(f64, Vec<f64>, Matrix)> {
    let p = x.columns();
    move |params: &[f64]| -> Option<(f64, Vec<f64>, Matrix)> {
        let beta = &params[..p];
        let theta = libm::exp(params[p]);
        if !(theta > 0.0) || !theta.is_finite() {
            return None;
        }
        let eta: Vec<f64> = (0..x.rows())
            .map(|i| total(row_of(x, i).iter().zip(beta).map(|(&xij, &b)| xij * b)))
            .collect();
        if eta.iter().any(|&e| e > 700.0) {
            return None;
        }
        let mu: Vec<f64> = eta.iter().map(|&e| libm::exp(e)).collect();
        let mut loglik = 0.0;
        let mut grad_theta = 0.0;
        let mut second_theta = 0.0;
        let mut weights_bb = Vec::with_capacity(mu.len());
        let mut resid_cross = Vec::with_capacity(mu.len());
        for (i, &yi) in y.iter().enumerate() {
            let m = mu[i];
            loglik += ln_gamma(yi + theta) - ln_gamma(theta) - ln_gamma(yi + 1.0)
                + theta * libm::log(theta / (theta + m))
                + yi * libm::log(m / (theta + m));
            grad_theta +=
                digamma(yi + theta) - digamma(theta) + libm::log(theta / (theta + m)) + 1.0
                    - (theta + yi) / (theta + m);
            second_theta += trigamma(yi + theta) - trigamma(theta) + 1.0 / theta
                - 1.0 / (theta + m)
                + (yi - m) / ((theta + m) * (theta + m));
            weights_bb.push(m * theta * (theta + yi) / ((theta + m) * (theta + m)));
            resid_cross.push(m * (yi - m) / ((theta + m) * (theta + m)));
        }
        let scaled: Vec<f64> = y
            .iter()
            .zip(&mu)
            .map(|(&yi, &m)| theta * (yi - m) / (theta + m))
            .collect();
        let mut grad = cross_vector(x, &scaled);
        grad.push(theta * grad_theta);
        let info_bb = cross_weighted(x, &weights_bb);
        let cross = cross_vector(x, &resid_cross);
        let info_tt = -(theta * grad_theta + theta * theta * second_theta);
        let dim = p + 1;
        let info = Matrix::from_fn(dim, dim, |u, v| {
            if u < p && v < p {
                info_bb[(u, v)]
            } else if u == p && v == p {
                info_tt
            } else if u == p {
                -theta * cross[v]
            } else {
                -theta * cross[u]
            }
        });
        (loglik.is_finite() && grad.iter().all(|g| g.is_finite())).then_some((loglik, grad, info))
    }
}

/// One NB2 fit: coefficients, theta, their standard errors and the optimum.
struct NegBinFit {
    beta: Vec<f64>,
    se_beta: Vec<Option<f64>>,
    theta: f64,
    se_theta: Option<f64>,
    loglik: f64,
    iterations: usize,
}

/// Fits NB2 on `x` starting from `start_beta` and `start_theta`.
fn negbin_start(
    x: &Matrix,
    y: &[f64],
    start_beta: &[f64],
    start_theta: f64,
) -> Option<NegBinFit> {
    let p = x.columns();
    let mut start = start_beta.to_vec();
    start.push(libm::log(start_theta));
    let eval = negbin_eval(x, y);
    let fitted_out = maximise(&start, &eval)?;
    let se_flat = standard_errors(&fitted_out.info)?;
    let theta = libm::exp(fitted_out.params[p]);
    let se_theta = se_flat[p].map(|se_tau| theta * se_tau);
    Some(NegBinFit {
        beta: fitted_out.params[..p].to_vec(),
        se_beta: se_flat[..p].to_vec(),
        theta,
        se_theta,
        loglik: fitted_out.loglik,
        iterations: fitted_out.iterations,
    })
}

/// Fits NB2 on `x`, first from the moment estimate of theta at the starting
/// means, then from theta = 1 when the moment start does not converge. The
/// moment start keeps the observed information positive definite on the path
/// for the mildly overdispersed data where theta = 1 can be indefinite.
fn negbin_fit(x: &Matrix, y: &[f64], start_beta: &[f64], start_mu: &[f64]) -> Option<NegBinFit> {
    let numerator = total(start_mu.iter().map(|&m| m * m));
    let excess = total(
        y.iter()
            .zip(start_mu)
            .map(|(&yi, &m)| (yi - m) * (yi - m) - m),
    );
    let moment = if excess > 0.0 {
        (numerator / excess).clamp(1e-3, 1e4)
    } else {
        1e4
    };
    match negbin_start(x, y, start_beta, moment) {
        Some(fit) => Some(fit),
        None => negbin_start(x, y, start_beta, 1.0),
    }
}

/// Fits negative binomial regression by joint Newton-Raphson with step
/// halving, starting from the Poisson fit.
pub fn negbin(x: &Matrix, y: &[f64]) -> Option<NegBin> {
    let start = poisson(x, y)?;
    let fit = negbin_fit(x, y, &start.beta, &start.fitted)?;
    let mu = means(x, &fit.beta)?;
    let n = y.len();
    let ones = Matrix::from_columns(n, 1, vec![1.0; n]).ok()?;
    let mean_y = total(y.iter().copied()) / n as f64;
    if !(mean_y > 0.0) {
        return None;
    }
    let null_mu_start = vec![mean_y; n];
    let null_fit = negbin_fit(&ones, y, &[libm::log(mean_y)], &null_mu_start)?;
    let null_mu = vec![mean_y; n];
    let variances: Vec<f64> = mu.iter().map(|&m| m + m * m / fit.theta).collect();
    Some(NegBin {
        beta: fit.beta,
        se: fit.se_beta,
        theta: fit.theta,
        se_theta: fit.se_theta,
        fitted: mu.clone(),
        loglik: fit.loglik,
        null_loglik: null_fit.loglik,
        deviance: negbin_deviance(y, &mu, fit.theta),
        null_deviance: negbin_deviance(y, &null_mu, fit.theta),
        pearson_chi2: pearson_chi2(y, &mu, &variances),
        iterations: fit.iterations,
    })
}
