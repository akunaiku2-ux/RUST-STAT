//! Survival cores: the Kaplan-Meier product-limit estimator with
//! Greenwood standard errors, and Cox proportional hazards estimation
//! by Newton-Raphson on the Efron partial likelihood.
//! Specification: `docs/literature/survival.md`.

use stat_linalg::{Cholesky, Matrix};

use crate::reg::coefficients::total;

/// One event-time row of a Kaplan-Meier curve.
pub struct KmStep {
    pub time: f64,
    pub n_risk: usize,
    pub n_event: usize,
    pub survival: f64,
    /// Greenwood standard error; undefined once the survival reaches 0.
    pub se: Option<f64>,
    /// Log-transform interval bounds at the requested level.
    pub lower: Option<f64>,
    pub upper: Option<f64>,
}

/// A Kaplan-Meier curve: step rows at the event times, the median, and
/// the case and event counts.
pub struct KmCurve {
    pub steps: Vec<KmStep>,
    pub median: Option<f64>,
    pub n: usize,
    pub events: usize,
}

/// The product-limit estimate of one curve. Cases censored at a time t
/// stay at risk for the events at t. `zcrit` is the two-sided normal
/// critical value of the requested confidence level.
pub fn kaplan_meier(times: &[f64], events: &[bool], zcrit: f64) -> KmCurve {
    let n = times.len();
    let events_total = events.iter().filter(|&&event| event).count();
    let mut ordered: Vec<(f64, bool)> = times
        .iter()
        .copied()
        .zip(events.iter().copied())
        .collect();
    ordered.sort_by(|a, b| a.0.total_cmp(&b.0));
    let max_time = ordered.last().map_or(0.0, |(time, _)| *time);
    let mut steps: Vec<KmStep> = Vec::new();
    let mut survival = 1.0;
    let mut greenwood = 0.0;
    let mut at_risk = n;
    let mut index = 0;
    while index < n {
        let time = ordered[index].0;
        let mut next = index;
        let mut deaths = 0_usize;
        while next < n && ordered[next].0 == time {
            if ordered[next].1 {
                deaths += 1;
            }
            next += 1;
        }
        if deaths > 0 {
            let risk = at_risk;
            survival *= (risk - deaths) as f64 / risk as f64;
            let (se, lower, upper) = if risk > deaths {
                greenwood += deaths as f64 / (risk as f64 * (risk - deaths) as f64);
                let root = greenwood.sqrt();
                let log_survival = libm::log(survival);
                (
                    Some(survival * root),
                    Some(libm::exp(log_survival - zcrit * root)),
                    Some(libm::exp(log_survival + zcrit * root).min(1.0)),
                )
            } else {
                (None, None, None)
            };
            steps.push(KmStep {
                time,
                n_risk: risk,
                n_event: deaths,
                survival,
                se,
                lower,
                upper,
            });
        }
        at_risk -= next - index;
        index = next;
    }
    let mut median = None;
    for (position, step) in steps.iter().enumerate() {
        if (step.survival - 0.5).abs() <= 1e-12 {
            let end = steps.get(position + 1).map_or(max_time, |next| next.time);
            median = Some(0.5 * (step.time + end));
            break;
        }
        if step.survival < 0.5 {
            median = Some(step.time);
            break;
        }
    }
    KmCurve {
        steps,
        median,
        n,
        events: events_total,
    }
}

/// A Cox proportional hazards fit.
pub struct CoxFit {
    pub beta: Vec<f64>,
    pub se: Vec<f64>,
    pub loglik: f64,
    pub concordance: Option<f64>,
    pub iterations: usize,
}

/// Why a Cox fit failed.
pub enum CoxFail {
    /// The information matrix is singular at some iteration or at the
    /// optimum.
    Singular,
    /// The iteration did not converge, or a step could not improve the
    /// log-likelihood (the separation case diverges like this).
    NoConvergence,
}

/// The log partial likelihood and, when requested, its gradient and the
/// observed information at one coefficient vector.
struct CoxEval {
    loglik: f64,
    grad: Vec<f64>,
    info: Vec<f64>,
}

/// Subjects grouped by equal time, the groups in descending time order,
/// so risk sets grow cumulatively while scanning them.
fn time_groups(times: &[f64]) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..times.len()).collect();
    order.sort_by(|&a, &b| times[b].total_cmp(&times[a]));
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for index in order {
        match groups.last_mut() {
            Some(group) if times[group[0]] == times[index] => group.push(index),
            _ => groups.push(vec![index]),
        }
    }
    groups
}

/// The Efron partial likelihood at `beta`. Risk-set sums are accumulated
/// over the descending time groups; the exponentials are scaled by a
/// running offset (the largest linear predictor in the risk set so
/// far), and the log-likelihood is corrected by the offsets. Returns
/// `None` when a denominator or the result is not finite and positive.
fn cox_eval(
    x: &Matrix,
    groups: &[Vec<usize>],
    events: &[bool],
    beta: &[f64],
    derivatives: bool,
) -> Option<CoxEval> {
    let p = beta.len();
    let linear: Vec<f64> = (0..x.rows())
        .map(|row| total((0..p).map(|column| x[(row, column)] * beta[column])))
        .collect();
    let mut offset = f64::NEG_INFINITY;
    let mut sum0 = 0.0;
    let mut sum1 = vec![0.0; p];
    let mut sum2 = vec![0.0; p * p];
    let mut grad = vec![0.0; p];
    let mut info = vec![0.0; p * p];
    let mut loglik = 0.0;
    let mut offset_total = 0.0;
    for group in groups {
        for &row in group {
            if linear[row] > offset {
                let scale = if offset.is_finite() {
                    libm::exp(offset - linear[row])
                } else {
                    0.0
                };
                offset = linear[row];
                sum0 *= scale;
                if derivatives {
                    sum1.iter_mut().for_each(|value| *value *= scale);
                    sum2.iter_mut().for_each(|value| *value *= scale);
                }
            }
            let weight = libm::exp(linear[row] - offset);
            sum0 += weight;
            if derivatives {
                for a in 0..p {
                    let xa = x[(row, a)];
                    sum1[a] += weight * xa;
                    for b in 0..p {
                        sum2[a * p + b] += weight * xa * x[(row, b)];
                    }
                }
            }
            if events[row] {
                loglik += linear[row];
                if derivatives {
                    for a in 0..p {
                        grad[a] += x[(row, a)];
                    }
                }
            }
        }
        let deaths = group.iter().filter(|&&row| events[row]).count();
        if deaths == 0 {
            continue;
        }
        let (mut event0, mut event1, mut event2) = (0.0, vec![0.0; p], vec![0.0; p * p]);
        for &row in group.iter().filter(|&&row| events[row]) {
            let weight = libm::exp(linear[row] - offset);
            event0 += weight;
            if derivatives {
                for a in 0..p {
                    let xa = x[(row, a)];
                    event1[a] += weight * xa;
                    for b in 0..p {
                        event2[a * p + b] += weight * xa * x[(row, b)];
                    }
                }
            }
        }
        offset_total += offset * deaths as f64;
        for step in 0..deaths {
            let fraction = step as f64 / deaths as f64;
            let denom = sum0 - fraction * event0;
            if !(denom > 0.0) || !denom.is_finite() {
                return None;
            }
            loglik -= libm::log(denom);
            if derivatives {
                let mut mean = vec![0.0; p];
                for a in 0..p {
                    mean[a] = (sum1[a] - fraction * event1[a]) / denom;
                    grad[a] -= mean[a];
                }
                for a in 0..p {
                    for b in 0..p {
                        let second = (sum2[a * p + b] - fraction * event2[a * p + b]) / denom;
                        info[a * p + b] += second - mean[a] * mean[b];
                    }
                }
            }
        }
    }
    let loglik = loglik - offset_total;
    if !loglik.is_finite()
        || grad.iter().any(|value| !value.is_finite())
        || info.iter().any(|value| !value.is_finite())
    {
        return None;
    }
    Some(CoxEval {
        loglik,
        grad,
        info,
    })
}

/// Harrell's concordance index: over the pairs whose earlier case had
/// an event and whose times differ, the share scoring 1 (the earlier
/// case has the larger linear predictor) plus 0.5 per risk tie. `None`
/// when no comparable pair exists.
fn concordance(x: &Matrix, beta: &[f64], times: &[f64], events: &[bool]) -> Option<f64> {
    let n = times.len();
    let p = beta.len();
    let risk: Vec<f64> = (0..n)
        .map(|row| total((0..p).map(|column| x[(row, column)] * beta[column])))
        .collect();
    let mut unique = risk.clone();
    unique.sort_by(|a, b| a.total_cmp(b));
    unique.dedup();
    let rank = |value: f64| unique.partition_point(|&candidate| candidate < value);
    let mut counts = vec![0_usize; unique.len() + 1];
    let add = |counts: &mut Vec<usize>, at: usize| {
        let mut index = at + 1;
        while index < counts.len() {
            counts[index] += 1;
            index += index & index.wrapping_neg();
        }
    };
    let prefix = |counts: &Vec<usize>, upto: usize| {
        let mut index = upto;
        let mut total = 0_usize;
        while index > 0 {
            total += counts[index];
            index &= index - 1;
        }
        total
    };
    let (mut score, mut pairs) = (0.0, 0_usize);
    for group in time_groups(times) {
        for &row in &group {
            if events[row] {
                let at = rank(risk[row]);
                let below = prefix(&counts, at);
                let equal = prefix(&counts, at + 1) - below;
                score += below as f64 + 0.5 * equal as f64;
                pairs += prefix(&counts, counts.len() - 1);
            }
        }
        for &row in &group {
            add(&mut counts, rank(risk[row]));
        }
    }
    (pairs > 0).then(|| score / pairs as f64)
}

/// Cox estimation by Newton-Raphson on the Efron partial likelihood,
/// from beta = 0, with step halving. Convergence stops when the
/// largest applied coefficient change is at most 1e-12, after at most
/// 100 iterations.
pub fn cox(x: &Matrix, times: &[f64], events: &[bool]) -> Result<CoxFit, CoxFail> {
    let p = x.columns();
    let groups = time_groups(times);
    let mut beta = vec![0.0; p];
    let mut iterations = 0_usize;
    let mut converged = false;
    for _ in 0..100 {
        let current =
            cox_eval(x, &groups, events, &beta, true).ok_or(CoxFail::NoConvergence)?;
        let information = Matrix::from_fn(p, p, |a, b| current.info[a * p + b]);
        let chol = Cholesky::new(&information).map_err(|_| CoxFail::Singular)?;
        let step = chol.solve(&current.grad).map_err(|_| CoxFail::Singular)?;
        if step.iter().any(|value| !value.is_finite()) {
            return Err(CoxFail::NoConvergence);
        }
        let mut scale = 1.0;
        let mut accepted: Option<Vec<f64>> = None;
        for _ in 0..=30 {
            let trial: Vec<f64> = beta
                .iter()
                .zip(&step)
                .map(|(value, delta)| value + scale * delta)
                .collect();
            if let Some(trial_eval) = cox_eval(x, &groups, events, &trial, false)
                && trial_eval.loglik >= current.loglik - 1e-12
            {
                accepted = Some(trial);
                break;
            }
            scale *= 0.5;
        }
        let Some(trial) = accepted else {
            return Err(CoxFail::NoConvergence);
        };
        let change = trial
            .iter()
            .zip(&beta)
            .map(|(new, old)| (new - old).abs())
            .fold(0.0, f64::max);
        beta = trial;
        iterations += 1;
        if change <= 1e-12 {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(CoxFail::NoConvergence);
    }
    let optimality =
        cox_eval(x, &groups, events, &beta, true).ok_or(CoxFail::NoConvergence)?;
    let information = Matrix::from_fn(p, p, |a, b| optimality.info[a * p + b]);
    let covariance = Cholesky::new(&information)
        .map_err(|_| CoxFail::Singular)?
        .inverse()
        .map_err(|_| CoxFail::Singular)?;
    let se: Vec<f64> = (0..p).map(|column| covariance[(column, column)].sqrt()).collect();
    if se.iter().any(|value| !value.is_finite()) {
        return Err(CoxFail::Singular);
    }
    Ok(CoxFit {
        concordance: concordance(x, &beta, times, events),
        beta,
        se,
        loglik: optimality.loglik,
        iterations,
    })
}
