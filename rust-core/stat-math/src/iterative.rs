//! Iterative frameworks: expectation-maximization and Metropolis-Hastings sampling,
//! with the convergence diagnostics of the chains they produce.
//!
//! The drivers are model-agnostic: EM steps and MCMC proposals are supplied by the
//! caller, so latent-variable models (IRT, LCA, mixtures) and posterior samplers share
//! one convergence rule and one set of diagnostics. Formulas and sources are in
//! `docs/literature/iterative.md`.

use crate::random::RandomBits;
use crate::summation::sum;

/// A statistical model fitted by expectation-maximization.
///
/// `Parameters` is the parameter vector (or struct) being estimated and `Statistics`
/// the expected sufficient statistics of the E-step.
pub trait EmModel {
    /// The parameters, updated by the M-step.
    type Parameters: Clone;
    /// The expected sufficient statistics, produced by the E-step.
    type Statistics;

    /// The E-step: expected sufficient statistics at `parameters`.
    fn e_step(&self, parameters: &Self::Parameters) -> Self::Statistics;
    /// The M-step: the parameters that maximize the expected complete-data likelihood
    /// of `statistics`.
    fn m_step(&self, statistics: &Self::Statistics) -> Self::Parameters;
    /// The observed-data log-likelihood at `parameters`.
    fn log_likelihood(&self, parameters: &Self::Parameters) -> f64;
}

/// Stopping rule of [`run_em`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmSettings {
    /// The most E/M iterations to run.
    pub max_iterations: usize,
    /// Relative log-likelihood tolerance: stop when one iteration improves the
    /// log-likelihood by at most `tolerance * (1 + |log-likelihood|)`.
    pub tolerance: f64,
}

impl Default for EmSettings {
    fn default() -> Self {
        Self {
            max_iterations: 1000,
            tolerance: 1e-10,
        }
    }
}

/// The outcome of an EM run.
#[derive(Debug, Clone, PartialEq)]
pub struct EmResult<Parameters> {
    /// The parameters after the last M-step.
    pub parameters: Parameters,
    /// The observed-data log-likelihood at `parameters`.
    pub log_likelihood: f64,
    /// The number of E/M iterations performed.
    pub iterations: usize,
    /// Whether the relative log-likelihood change reached the tolerance.
    pub converged: bool,
    /// The log-likelihood before the first iteration and after each M-step.
    pub history: Vec<f64>,
}

/// Runs EM from `initial` until the relative log-likelihood change is within
/// `settings.tolerance`, or `settings.max_iterations` iterations are done. A
/// non-finite log-likelihood stops the run unconverged.
pub fn run_em<Model: EmModel>(
    model: &Model,
    initial: Model::Parameters,
    settings: &EmSettings,
) -> EmResult<Model::Parameters> {
    let mut parameters = initial;
    let mut current = model.log_likelihood(&parameters);
    let mut history = vec![current];
    let mut iterations = 0;
    let mut converged = false;
    for _ in 0..settings.max_iterations {
        let statistics = model.e_step(&parameters);
        parameters = model.m_step(&statistics);
        let next = model.log_likelihood(&parameters);
        iterations += 1;
        history.push(next);
        let improvement = (next - current).abs();
        current = next;
        if !current.is_finite() {
            break;
        }
        if improvement <= settings.tolerance * (1.0 + current.abs()) {
            converged = true;
            break;
        }
    }
    EmResult {
        parameters,
        log_likelihood: current,
        iterations,
        converged,
        history,
    }
}

/// Warmup, kept draws and thinning of a Metropolis-Hastings run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McmcSettings {
    /// Proposals discarded before sampling starts.
    pub warmup: usize,
    /// Kept draws in the resulting chain.
    pub draws: usize,
    /// Keep every `thin`-th post-warmup state; must be at least 1.
    pub thin: usize,
}

impl Default for McmcSettings {
    fn default() -> Self {
        Self {
            warmup: 1000,
            draws: 1000,
            thin: 1,
        }
    }
}

/// The outcome of a Metropolis-Hastings run.
#[derive(Debug, Clone, PartialEq)]
pub struct McmcResult<State> {
    /// The kept states, after warmup and thinning.
    pub samples: Vec<State>,
    /// Proposals accepted over the whole run, warmup included.
    pub accepted: usize,
    /// Proposals made over the whole run, warmup included.
    pub proposals: usize,
}

impl<State> McmcResult<State> {
    /// The share of accepted proposals; `NaN` when none was made.
    pub fn acceptance_rate(&self) -> f64 {
        if self.proposals == 0 {
            f64::NAN
        } else {
            self.accepted as f64 / self.proposals as f64
        }
    }
}

/// Runs a Metropolis-Hastings chain.
///
/// `log_density` is the unnormalized log target density. `propose` draws a candidate
/// from the current state and returns the candidate with the Hastings correction
/// `log q(current | candidate) - log q(candidate | current)`; symmetric proposals
/// return 0. Warmup proposals chain but are not kept.
pub fn metropolis_hastings<State, LogDensity, Propose, Random>(
    initial: State,
    log_density: &LogDensity,
    propose: &Propose,
    random: &mut Random,
    settings: &McmcSettings,
) -> McmcResult<State>
where
    State: Clone,
    LogDensity: Fn(&State) -> f64,
    Propose: Fn(&State, &mut Random) -> (State, f64),
    Random: RandomBits + ?Sized,
{
    let thin = settings.thin.max(1);
    let total = settings.warmup + settings.draws * thin;
    let mut state = initial;
    let mut log_density_state = log_density(&state);
    let mut samples = Vec::with_capacity(settings.draws);
    let mut accepted = 0;
    let mut proposals = 0;
    for step in 0..total {
        let (candidate, log_q_ratio) = propose(&state, random);
        let candidate_log_density = log_density(&candidate);
        proposals += 1;
        if libm::log(random.uniform()) < candidate_log_density - log_density_state + log_q_ratio {
            state = candidate;
            log_density_state = candidate_log_density;
            accepted += 1;
        }
        let kept_step = step + 1;
        if kept_step > settings.warmup && (kept_step - settings.warmup).is_multiple_of(thin) {
            samples.push(state.clone());
        }
    }
    McmcResult {
        samples,
        accepted,
        proposals,
    }
}

/// A symmetric normal random-walk proposal on the real line: the candidate is
/// `current + step * Z` with `Z` standard normal, and the Hastings correction is 0.
pub fn random_walk_step<Random: RandomBits + ?Sized>(
    current: &f64,
    step: f64,
    random: &mut Random,
) -> (f64, f64) {
    (*current + step * random.normal(), 0.0)
}

/// The common length of `chains`, or `NaN` inputs are reported by the callers through
/// the returned length 0: chains are truncated to the shortest length.
fn common_length(chains: &[Vec<f64>]) -> usize {
    chains.iter().map(Vec::len).min().unwrap_or(0)
}

/// The sample variance with divisor `n - 1`; `NaN` for fewer than two values.
fn sample_variance(values: &[f64]) -> f64 {
    let n = values.len();
    if n < 2 {
        return f64::NAN;
    }
    let mean = sum(values) / n as f64;
    let squares: f64 = values
        .iter()
        .map(|value| (value - mean) * (value - mean))
        .sum();
    squares / (n - 1) as f64
}

/// Gelman and Rubin's potential scale reduction factor (R-hat) of one or more chains
/// of a scalar quantity: values near 1 indicate that the chains mix into one
/// distribution. Chains are truncated to their common length; the result is `NaN`
/// with fewer than two chains, fewer than two draws per chain, or zero within-chain
/// variance.
pub fn rhat(chains: &[Vec<f64>]) -> f64 {
    let n = common_length(chains);
    if chains.len() < 2 || n < 2 {
        return f64::NAN;
    }
    let mut means = Vec::with_capacity(chains.len());
    let mut within_total = 0.0;
    for chain in chains {
        let taken = &chain[..n];
        means.push(sum(taken) / n as f64);
        within_total += sample_variance(taken);
    }
    let within = within_total / chains.len() as f64;
    if within.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || !within.is_finite() {
        return f64::NAN;
    }
    let between = n as f64 * sample_variance(&means);
    let variance_estimate = ((n - 1) as f64 * within + between) / n as f64;
    (variance_estimate / within).sqrt()
}

/// Split R-hat: each chain is cut in half and [`rhat`] is computed over the halves,
/// which also detects within-chain nonstationarity. `NaN` when a chain has fewer
/// than four draws.
pub fn split_rhat(chains: &[Vec<f64>]) -> f64 {
    let mut halves = Vec::with_capacity(chains.len() * 2);
    for chain in chains {
        let half = chain.len() / 2;
        if half < 2 {
            return f64::NAN;
        }
        halves.push(chain[..half].to_vec());
        halves.push(chain[chain.len() - half..].to_vec());
    }
    rhat(&halves)
}

/// The effective sample size of one or more chains: the number of independent draws
/// the chains are worth, from the pooled autocorrelations truncated by Geyer's
/// initial positive sequence (paired lag sums, made monotone). Chains are truncated
/// to their common length; constant chains give `NaN`.
pub fn effective_sample_size(chains: &[Vec<f64>]) -> f64 {
    let n = common_length(chains);
    let m = chains.len();
    if m == 0 || n < 2 {
        return f64::NAN;
    }
    let means: Vec<f64> = chains
        .iter()
        .map(|chain| sum(&chain[..n]) / n as f64)
        .collect();
    let within: f64 = chains
        .iter()
        .map(|chain| sample_variance(&chain[..n]))
        .sum::<f64>()
        / m as f64;
    if within.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || !within.is_finite() {
        return f64::NAN;
    }
    let autocorrelation = |lag: usize| -> f64 {
        if lag == 0 {
            return 1.0;
        }
        let mut covariance = 0.0;
        for (chain, mean) in chains.iter().zip(&means) {
            let taken = &chain[..n];
            let mut products = 0.0;
            for index in 0..(n - lag) {
                products += (taken[index] - mean) * (taken[index + lag] - mean);
            }
            covariance += products / (n - lag) as f64;
        }
        (covariance / m as f64) / within
    };
    let mut pair_sum = 0.0;
    let mut previous_pair = f64::INFINITY;
    let mut pair = 0;
    while 2 * pair + 1 < n {
        let lag_pair = autocorrelation(2 * pair) + autocorrelation(2 * pair + 1);
        if lag_pair < 0.0 {
            break;
        }
        let lag_pair = lag_pair.min(previous_pair);
        previous_pair = lag_pair;
        pair_sum += lag_pair;
        pair += 1;
    }
    let tau = 2.0 * pair_sum - 1.0;
    let total = (m * n) as f64;
    if tau > 0.0 { total / tau } else { total }
}
