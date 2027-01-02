//! The statistics of `general.reliability`: Cronbach's alpha with its Feldt interval and
//! McDonald's omega from a one-factor model fitted by maximum likelihood. Specification:
//! `docs/literature/reliability.md`.

use stat_linalg::{Cholesky, Matrix, SymmetricEigen};
use stat_math::distribution::{Continuous, FisherF, Normal};
use stat_math::summation::{dot, sum};

/// The compensated sum of an iterator of values (the summation kernel takes a slice).
pub(crate) fn total(values: impl Iterator<Item = f64>) -> f64 {
    let collected: Vec<f64> = values.collect();
    sum(&collected)
}

/// Nelder-Mead budget for one factor fit.
const MAX_ITERATIONS: usize = 20_000;
/// Penalty of a trial covariance matrix that is not positive definite; far above any
/// discrepancy a proper fit can reach (the discrepancy is near the number of items).
const PENALTY: f64 = 1.0e100;

/// The sample covariance matrix (denominator `n - 1`) of complete-case columns.
pub(crate) fn covariance(items: &[&[f64]]) -> Matrix {
    let k = items.len();
    let n = items.first().map_or(0, |column| column.len());
    let means: Vec<f64> = items
        .iter()
        .map(|column| total(column.iter().copied()) / n as f64)
        .collect();
    let centred: Vec<Vec<f64>> = items
        .iter()
        .zip(&means)
        .map(|(column, mean)| column.iter().map(|value| value - mean).collect())
        .collect();
    let denominator = (n - 1) as f64;
    Matrix::from_fn(k, k, |i, j| dot(&centred[i], &centred[j]) / denominator)
}

/// Cronbach's alpha of a scale, its standardized form, and the Feldt interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Alpha {
    /// Raw alpha from the covariances (Guttman's lambda 3).
    pub alpha: f64,
    /// Standardized alpha from the inter-item correlations.
    pub standardized: f64,
    /// Lower bound of the Feldt interval at the given outside probability.
    pub lower: f64,
    /// Upper bound of the Feldt interval.
    pub upper: f64,
}

/// Alpha and the Feldt interval of complete-case item columns at outside probability
/// `outside`. The interval is `NaN` unless the point estimate is below 1; standardized
/// alpha is `NaN` when an item is constant.
pub fn cronbach_alpha(items: &[&[f64]], outside: f64) -> Alpha {
    let nan = Alpha {
        alpha: f64::NAN,
        standardized: f64::NAN,
        lower: f64::NAN,
        upper: f64::NAN,
    };
    let k = items.len();
    let n = items.first().map_or(0, |column| column.len());
    if k < 2 || n < 2 {
        return nan;
    }
    let cov = covariance(items);
    Alpha::from_covariance(&cov, n, outside)
}

impl Alpha {
    /// The alpha quantities of a covariance matrix over `n` complete cases.
    pub(crate) fn from_covariance(cov: &Matrix, n: usize, outside: f64) -> Alpha {
        let k = cov.rows();
        let mut alpha = f64::NAN;
        let mut standardized = f64::NAN;
        let trace = total((0..k).map(|i| cov[(i, i)]));
        let total_variance = total((0..k).map(|i| total((0..k).map(move |j| cov[(i, j)]))));
        if total_variance > 0.0 && total_variance.is_finite() {
            alpha = k as f64 / (k - 1) as f64 * (1.0 - trace / total_variance);
        }
        if (0..k).all(|i| cov[(i, i)] > 0.0) {
            let mut pairs = Vec::new();
            for i in 0..k {
                for j in (i + 1)..k {
                    pairs.push(cov[(i, j)] / (cov[(i, i)] * cov[(j, j)]).sqrt());
                }
            }
            let pair_sum = total(pairs.iter().copied());
            let mean_r = pair_sum / (k * (k - 1) / 2) as f64;
            standardized = k as f64 * mean_r / (1.0 + (k - 1) as f64 * mean_r);
        }
        let (lower, upper) = feldt_interval(alpha, n, k, outside);
        Alpha {
            alpha,
            standardized,
            lower,
            upper,
        }
    }
}

/// The Feldt (1965) interval: `(1 - alpha) / (1 - alpha-hat)` follows an F distribution
/// with `n - 1` and `(n - 1)(k - 1)` degrees of freedom.
fn feldt_interval(alpha: f64, n: usize, k: usize, outside: f64) -> (f64, f64) {
    let usable = alpha < 1.0;
    let outside_ok = outside > 0.0 && outside < 1.0;
    if !usable || n < 2 || k < 2 || !outside_ok {
        return (f64::NAN, f64::NAN);
    }
    let law = match FisherF::new((n - 1) as f64, ((n - 1) * (k - 1)) as f64) {
        Ok(law) => law,
        Err(_) => return (f64::NAN, f64::NAN),
    };
    let spread = 1.0 - alpha;
    (
        1.0 - spread * law.quantile(1.0 - outside / 2.0),
        1.0 - spread * law.quantile(outside / 2.0),
    )
}

/// McDonald's omega of a scale and the fitted one-factor parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Omega {
    /// Coefficient omega; `NaN` when the fit is undefined.
    pub omega: f64,
    /// Fitted loadings (empty when undefined).
    pub loadings: Vec<f64>,
    /// Fitted uniquenesses (empty when undefined).
    pub uniquenesses: Vec<f64>,
}

impl Omega {
    fn undefined() -> Omega {
        Omega {
            omega: f64::NAN,
            loadings: Vec::new(),
            uniquenesses: Vec::new(),
        }
    }

    /// Omega of fitted parameters: `(sum lambda)^2 / ((sum lambda)^2 + sum psi)`.
    pub(crate) fn of(loadings: &[f64], uniquenesses: &[f64]) -> f64 {
        let sum_lambda = total(loadings.iter().copied());
        let signal = sum_lambda * sum_lambda;
        let noise = total(uniquenesses.iter().copied());
        signal / (signal + noise)
    }
}

/// Coefficient omega of complete-case item columns: a one-factor congeneric model fitted
/// by maximum likelihood on the covariance matrix. Undefined (`NaN`) below three items,
/// with a constant item, a non-positive-definite covariance matrix, or no convergence.
pub fn mcdonald_omega(items: &[&[f64]]) -> Omega {
    let k = items.len();
    let n = items.first().map_or(0, |column| column.len());
    if k < 3 || n < 2 {
        return Omega::undefined();
    }
    let cov = covariance(items);
    omega_of_covariance(&cov)
}

/// Omega of a covariance matrix, fitting from scratch.
pub(crate) fn omega_of_covariance(cov: &Matrix) -> Omega {
    match fit_one_factor(cov, None, 1e-10) {
        Some((loadings, uniquenesses)) => Omega {
            omega: Omega::of(&loadings, &uniquenesses),
            loadings,
            uniquenesses,
        },
        None => Omega::undefined(),
    }
}

/// Fits `Sigma = lambda lambda' + Psi` to `s` by maximum likelihood, starting from
/// `start` when given (a warm start for bootstrap refits) and from iterated principal
/// axes otherwise. `tolerance` is the relative simplex-size stopping tolerance for
/// Nelder-Mead. Returns the loadings and uniquenesses, or `None` when the fit is
/// undefined or does not converge inside the iteration budget.
pub(crate) fn fit_one_factor(
    s: &Matrix,
    start: Option<(&[f64], &[f64])>,
    tolerance: f64,
) -> Option<(Vec<f64>, Vec<f64>)> {
    let k = s.rows();
    let variances: Vec<f64> = (0..k).map(|i| s[(i, i)]).collect();
    let variances_ok = variances
        .iter()
        .all(|&value| value > 0.0 && value.is_finite());
    if !variances_ok {
        return None;
    }
    if Cholesky::new(s).is_err() {
        return None;
    }
    let (mut loadings, mut uniquenesses) = match start {
        Some((lambda, psi)) if lambda.len() == k && psi.len() == k => {
            (lambda.to_vec(), psi.to_vec())
        }
        _ => principal_axis_start(s, &variances)?,
    };
    let uniquenesses_ok = uniquenesses.iter().all(|&value| value > 0.0);
    if !uniquenesses_ok {
        return None;
    }
    let warm = start.is_some();
    let sds: Vec<f64> = variances.iter().map(|value| value.sqrt()).collect();
    let mut x: Vec<f64> = loadings
        .iter()
        .copied()
        .chain(uniquenesses.iter().map(|value| libm::log(*value)))
        .collect();
    let (loading_step, log_psi_step) = if warm { (0.02, 0.05) } else { (0.1, 0.25) };
    let steps: Vec<f64> = sds
        .iter()
        .map(|sd| loading_step * sd)
        .chain(std::iter::repeat(log_psi_step))
        .take(2 * k)
        .collect();
    let converged = nelder_mead(&mut x, &steps, tolerance, |x| {
        discrepancy(s, &x[..k], &x[k..])
    });
    if !converged {
        return None;
    }
    loadings = x[..k].to_vec();
    uniquenesses = x[k..].iter().map(|log_psi| libm::exp(*log_psi)).collect();
    if total(loadings.iter().copied()) < 0.0 {
        loadings.iter_mut().for_each(|value| *value = -*value);
    }
    if loadings
        .iter()
        .chain(&uniquenesses)
        .all(|value| value.is_finite())
    {
        Some((loadings, uniquenesses))
    } else {
        None
    }
}

/// Principal-axis starting loadings on the correlation matrix, iterated to convergence,
/// scaled back to the covariance metric with floored uniquenesses.
fn principal_axis_start(s: &Matrix, variances: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
    let k = s.rows();
    let sds: Vec<f64> = variances.iter().map(|value| value.sqrt()).collect();
    let corr = |i: usize, j: usize| s[(i, j)] / (sds[i] * sds[j]);
    let mut communality: Vec<f64> = (0..k)
        .map(|i| {
            (0..k)
                .filter(|&j| j != i)
                .map(|j| corr(i, j).abs())
                .fold(0.0_f64, f64::max)
                .min(0.999_999)
        })
        .collect();
    let mut loadings = vec![0.0; k];
    for _ in 0..1000 {
        let reduced = Matrix::from_fn(
            k,
            k,
            |i, j| {
                if i == j { communality[i] } else { corr(i, j) }
            },
        );
        let eigen = SymmetricEigen::new(&reduced).ok()?;
        let top = k - 1;
        let value = eigen.values[top];
        let value_ok = value > 0.0 && value.is_finite();
        if !value_ok {
            return None;
        }
        let scale = value.sqrt();
        let mut next = vec![0.0; k];
        for i in 0..k {
            next[i] = scale * eigen.vectors[(i, top)];
        }
        if total(next.iter().copied()) < 0.0 {
            next.iter_mut().for_each(|value| *value = -*value);
        }
        let shifted = next
            .iter()
            .zip(&communality)
            .map(|(loading, old)| (loading * loading - old).abs())
            .fold(0.0_f64, f64::max);
        communality = next
            .iter()
            .map(|loading| (loading * loading).min(0.999_999))
            .collect();
        loadings = next;
        if shifted < 1e-12 {
            break;
        }
    }
    let loadings: Vec<f64> = loadings
        .iter()
        .zip(&sds)
        .map(|(loading, sd)| loading * sd)
        .collect();
    let uniquenesses: Vec<f64> = variances
        .iter()
        .zip(&loadings)
        .map(|(variance, loading)| (variance - loading * loading).max(variance * 1e-6))
        .collect();
    Some((loadings, uniquenesses))
}

/// The normal-theory discrepancy `log |Sigma| + tr(S Sigma^{-1})` of the one-factor
/// model with loadings `lambda` and uniquenesses `exp(log_psi)`.
fn discrepancy(s: &Matrix, lambda: &[f64], log_psi: &[f64]) -> f64 {
    let k = s.rows();
    if lambda.iter().chain(log_psi).any(|value| !value.is_finite()) {
        return PENALTY;
    }
    let psi: Vec<f64> = log_psi.iter().map(|value| libm::exp(*value)).collect();
    let sigma = Matrix::from_fn(k, k, |i, j| {
        lambda[i] * lambda[j] + if i == j { psi[i] } else { 0.0 }
    });
    let Ok(cholesky) = Cholesky::new(&sigma) else {
        return PENALTY;
    };
    let factor = cholesky.l();
    let log_det = 2.0
        * total((0..k).map(|i| {
            let pivot = factor[(i, i)];
            if pivot > 0.0 {
                libm::log(pivot)
            } else {
                f64::NAN
            }
        }));
    let Ok(inverse) = cholesky.inverse() else {
        return PENALTY;
    };
    let trace = total((0..k).map(|i| total((0..k).map(|j| s[(i, j)] * inverse[(j, i)]))));
    let value = log_det + trace;
    if value.is_finite() { value } else { PENALTY }
}

/// Deterministic Nelder-Mead minimisation from `x` with the given initial simplex steps;
/// `true` when the simplex collapses to the relative tolerance inside the budget.
fn nelder_mead(
    x: &mut Vec<f64>,
    steps: &[f64],
    tolerance: f64,
    objective: impl Fn(&[f64]) -> f64,
) -> bool {
    let dim = x.len();
    let mut simplex: Vec<Vec<f64>> = vec![x.clone()];
    for coordinate in 0..dim {
        let mut vertex = x.clone();
        vertex[coordinate] += steps[coordinate];
        simplex.push(vertex);
    }
    let mut values: Vec<f64> = simplex.iter().map(|vertex| objective(vertex)).collect();
    let ranked = |values: &[f64]| {
        let mut order: Vec<usize> = (0..values.len()).collect();
        order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
        order
    };
    for _ in 0..MAX_ITERATIONS {
        let order = ranked(&values);
        simplex = order.iter().map(|&i| simplex[i].clone()).collect();
        values = order.iter().map(|&i| values[i]).collect();
        let best = &simplex[0];
        let collapsed = (0..dim).all(|coordinate| {
            let spread = simplex
                .iter()
                .map(|vertex| (vertex[coordinate] - best[coordinate]).abs())
                .fold(0.0_f64, f64::max);
            spread <= tolerance * (1.0 + best[coordinate].abs())
        });
        if collapsed {
            *x = simplex[0].clone();
            return true;
        }
        let centroid: Vec<f64> = (0..dim)
            .map(|coordinate| {
                total(simplex[..dim].iter().map(|vertex| vertex[coordinate])) / dim as f64
            })
            .collect();
        let worst = simplex[dim].clone();
        let reflected: Vec<f64> = centroid
            .iter()
            .zip(&worst)
            .map(|(centre, value)| centre + (centre - value))
            .collect();
        let reflected_value = objective(&reflected);
        if reflected_value < values[0] {
            let expanded: Vec<f64> = centroid
                .iter()
                .zip(&reflected)
                .map(|(centre, value)| centre + 2.0 * (value - centre))
                .collect();
            let expanded_value = objective(&expanded);
            if expanded_value < reflected_value {
                simplex[dim] = expanded;
                values[dim] = expanded_value;
            } else {
                simplex[dim] = reflected;
                values[dim] = reflected_value;
            }
        } else if reflected_value < values[dim - 1] {
            simplex[dim] = reflected;
            values[dim] = reflected_value;
        } else {
            let contracted: Vec<f64> = if reflected_value < values[dim] {
                centroid
                    .iter()
                    .zip(&worst)
                    .map(|(centre, value)| centre + 0.5 * (value - centre))
                    .collect()
            } else {
                centroid
                    .iter()
                    .zip(&reflected)
                    .map(|(centre, value)| centre + 0.5 * (value - centre))
                    .collect()
            };
            let contracted_value = objective(&contracted);
            if contracted_value < values[dim] {
                simplex[dim] = contracted;
                values[dim] = contracted_value;
            } else {
                let best_vertex = simplex[0].clone();
                for vertex in &mut simplex[1..] {
                    for coordinate in 0..dim {
                        vertex[coordinate] = best_vertex[coordinate]
                            + 0.5 * (vertex[coordinate] - best_vertex[coordinate]);
                    }
                }
                for i in 1..=dim {
                    values[i] = objective(&simplex[i]);
                }
            }
        }
    }
    false
}

/// Split-half reliability of a scale: the correlation of the two half scores, its Fisher
/// interval, the Spearman-Brown step-up with the transformed interval, and Guttman
/// lambda 4. Fields are `NaN` when undefined (a half without variance, a total score
/// without variance, a halves correlation of -1 for the step-up, or fewer than four
/// cases for the interval).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitHalf {
    /// Pearson correlation of the two half scores.
    pub halves_correlation: f64,
    /// Lower bound of the Fisher interval of the halves correlation.
    pub lower: f64,
    /// Upper bound of the Fisher interval of the halves correlation.
    pub upper: f64,
    /// Spearman-Brown step-up of the halves correlation to the full length.
    pub spearman_brown: f64,
    /// Lower bound of the step-up interval (the correlation bounds stepped up).
    pub sb_lower: f64,
    /// Upper bound of the step-up interval.
    pub sb_upper: f64,
    /// Guttman lambda 4 from the half-score and total-score variances.
    pub lambda4: f64,
    /// Mean of the first half score.
    pub first_mean: f64,
    /// Standard deviation of the first half score.
    pub first_sd: f64,
    /// Mean of the second half score.
    pub second_mean: f64,
    /// Standard deviation of the second half score.
    pub second_sd: f64,
    /// Number of items in the first half.
    pub first_items: usize,
    /// Number of items in the second half.
    pub second_items: usize,
}

/// The Spearman-Brown step-up of a halves correlation to twice the length.
fn step_up(r: f64) -> f64 {
    2.0 * r / (1.0 + r)
}

/// Split-half reliability of complete-case item columns at outside probability
/// `outside`. With `odd_even` the halves are the items at even and odd positions
/// (0-based); otherwise the first half is the first `k / 2` items and the second half
/// the rest. The Fisher interval of the halves correlation (variance `1 / (n - 3)`) is
/// stepped up bound by bound, which the monotone step-up makes valid.
pub fn split_half(items: &[&[f64]], odd_even: bool, outside: f64) -> SplitHalf {
    let k = items.len();
    let n = items.first().map_or(0, |column| column.len());
    let mut found = SplitHalf {
        halves_correlation: f64::NAN,
        lower: f64::NAN,
        upper: f64::NAN,
        spearman_brown: f64::NAN,
        sb_lower: f64::NAN,
        sb_upper: f64::NAN,
        lambda4: f64::NAN,
        first_mean: f64::NAN,
        first_sd: f64::NAN,
        second_mean: f64::NAN,
        second_sd: f64::NAN,
        first_items: 0,
        second_items: 0,
    };
    if k < 2 || n < 2 {
        return found;
    }
    let first: Vec<usize> = if odd_even {
        (0..k).step_by(2).collect()
    } else {
        (0..k / 2).collect()
    };
    let second: Vec<usize> = if odd_even {
        (1..k).step_by(2).collect()
    } else {
        (k / 2..k).collect()
    };
    let cov = covariance(items);
    let cov = &cov;
    let block = |rows: &[usize], cols: &[usize]| {
        total(
            rows.iter()
                .flat_map(|&i| cols.iter().map(move |&j| cov[(i, j)])),
        )
    };
    let var_first = block(&first, &first);
    let var_second = block(&second, &second);
    let cov_halves = block(&first, &second);
    let total_var = var_first + var_second + 2.0 * cov_halves;
    let mean_of = |indices: &[usize]| {
        total(
            indices
                .iter()
                .map(|&j| total(items[j].iter().copied()) / n as f64),
        )
    };
    found.first_items = first.len();
    found.second_items = second.len();
    found.first_mean = mean_of(&first);
    found.second_mean = mean_of(&second);
    if var_first >= 0.0 {
        found.first_sd = var_first.sqrt();
    }
    if var_second >= 0.0 {
        found.second_sd = var_second.sqrt();
    }
    if total_var > 0.0 {
        found.lambda4 = 2.0 * (1.0 - (var_first + var_second) / total_var);
    }
    if var_first > 0.0 && var_second > 0.0 {
        let r = (cov_halves / (var_first * var_second).sqrt()).clamp(-1.0, 1.0);
        found.halves_correlation = r;
        if r > -1.0 {
            found.spearman_brown = step_up(r);
        }
        if n >= 4 && r.abs() < 1.0 && outside > 0.0 && outside < 1.0 {
            let reach = Normal::standard().upper_quantile(outside / 2.0) / ((n - 3) as f64).sqrt();
            let centre = libm::atanh(r);
            found.lower = libm::tanh(centre - reach);
            found.upper = libm::tanh(centre + reach);
            found.sb_lower = step_up(found.lower);
            found.sb_upper = step_up(found.upper);
        }
    }
    found
}
