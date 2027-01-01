# Iterative frameworks: EM and MCMC (C-013 specification)

- Status: specification and implementation completed 2026-12-23 (task C-013), before the
  latent-variable methods that build on it (IRT, LCA, MICE, Bayes, selected SEM).
- Scope: `rust-core/stat-math/src/iterative.rs` — a model-agnostic EM driver, a
  Metropolis-Hastings driver with warmup/thinning, and the convergence diagnostics
  R-hat, split R-hat and effective sample size. No method is registered by this task;
  concrete models supply the E/M steps and proposals.
- Conventions: one stopping rule for EM (relative log-likelihood change), one Hastings
  correction convention for MCMC (the proposal closure returns
  `log q(current | candidate) - log q(candidate | current)`, zero for symmetric
  proposals), and diagnostics computed on scalar chains truncated to a common length.

## Search log (2026-12-23)

| Purpose | Source | Verified |
|---|---|---|
| EM algorithm and monotonicity | Dempster, Laird and Rubin (1977), JRSS B 39(1), 1-22 | DOI 10.1111/j.2517-6161.1977.tb01685.x; likelihood non-decrease across E/M pairs |
| Mixture EM details and stopping | McLachlan and Peel (2000), *Finite Mixture Models*, Wiley | book record (no DOI); responsibilities, weighted M-step closed forms used in the tests |
| Metropolis algorithm | Metropolis, Rosenbluth, Rosenbluth, Teller and Teller (1953), J. Chem. Phys. 21(6), 1087-1091 | DOI 10.1063/1.1699114 |
| Hastings generalization | Hastings (1970), Biometrika 57(1), 97-109 | DOI 10.1093/biomet/57.1.97 |
| R-hat | Gelman and Rubin (1992), Statist. Sci. 7(4), 457-472 | DOI 10.1214/ss/1177011136; B, W and pooled variance definitions below |
| Split R-hat and ESS practice | Vehtari, Gelman, Simpson, Carpenter and Burkner (2021), Bayesian Analysis 16(2), 667-718 | DOI 10.1214/20-BA1221 (confirmed against the publisher record); splitting rationale; rank normalization is not used here (recorded as a later refinement) |
| ESS estimator | Geyer (1992) initial positive sequence, as summarized in Vehtari et al. (2021) | paired lag sums truncated at the first negative pair, enforced monotone |

## Expectation-maximization

The driver owns only the iteration and the stopping rule. A model supplies three
operations on its parameter type: `e_step` (expected sufficient statistics),
`m_step` (the maximizer of the expected complete-data log-likelihood) and
`log_likelihood` (observed-data). The run starts from caller-supplied initial
parameters, records the initial log-likelihood and the value after every M-step, and
stops when one iteration improves the log-likelihood by at most
`tolerance * (1 + |log-likelihood|)`, or after `max_iterations` iterations. A
non-finite log-likelihood stops the run unconverged. Because the E/M pair can only
raise the observed likelihood, the recorded history is non-decreasing up to rounding;
the tests assert this directly.

## Metropolis-Hastings

A proposal kernel is a closure from the current state to a candidate plus the Hastings
correction `log q(current | candidate) - log q(candidate | current)`. The driver
accepts with probability `min(1, exp(log target ratio + correction))`, discards the
warmup proposals, and keeps every `thin`-th subsequent state. `random_walk_step`
provides the symmetric normal proposal on the real line (correction zero). Draws come
from the caller's `RandomBits` stream, whose conversions are fixed in
`stat-math/src/random.rs`, so a seed reproduces a chain byte-for-byte on one platform;
accept/reject decisions can still differ in the last ulp across platforms through
transcendental functions, so tests assert distributional bands, not exact streams.

## Convergence diagnostics

For `m` chains of common length `n` (longer chains are truncated), with within-chain
variances `s_j^2` (divisor `n - 1`) and chain means:

```text
W       = mean_j s_j^2
B       = n * var(chain means, divisor m - 1)
var-hat = ((n - 1) * W + B) / n
R-hat   = sqrt(var-hat / W)
```

Split R-hat applies the same formulas to the `2m` half-chains. Effective sample size
uses the pooled autocorrelations `rho_t` (covariances centred per chain, scaled by
`W`), pairs them as `P_k = rho_{2k} + rho_{2k+1}`, truncates at the first negative
pair, enforces monotone decrease of the pairs, and reports
`ESS = m * n / tau` with `tau = -1 + 2 * sum_k P_k`. Fewer than two chains (R-hat),
short chains, or zero within-chain variance give `NaN`.

## Published values and anchors in the tests

| Data | Values | Source |
|---|---|---|
| 120 points, 60 N(-2, 0.8) + 60 N(2.5, 1.2), seed 7 | EM fit mu (-2.16826654, 2.39186491), sd (0.70868501, 1.01789571), weights (0.49904421, 0.50095579), log-likelihood -232.1752718553 | independent NumPy EM recomputation for C-013 |
| Identical chain pair, n = 2000 | R-hat = sqrt(1999/2000) exactly (B = 0) | algebra |
| Two chains 5 apart, n = 2000 | R-hat > 3 | Gelman-Rubin formula on constructed chains |
| AR(1), rho = 0.9, n = 4000 | ESS near n (1 - rho) / (1 + rho) = 210 (band 50-700 asserted) | theory; NumPy twin gave 247 |
| Random-walk MH targeting N(2, 0.5^2) | mean 2, sd 0.5, split R-hat < 1.01 over two chains | distributional bands (platform-safe) |
| Independence MH, proposal N(2, 0.8^2) | target sd 0.5 recovered only with the Hastings correction (uncorrected stationary sd would be 0.424) | algebra |

## Not in this version

- Rank-normalized and folded split R-hat (Vehtari et al. 2021) and bulk/tail ESS:
  recorded as refinements; the classic and split forms here cover the convergence
  question the downstream samplers must answer first.
- Gibbs sampling and Hamiltonian Monte Carlo: the Hastings interface admits Gibbs
  kernels (a full conditional draw has correction zero along that coordinate), but no
  driver is shipped until a method needs one.
- Adaptive proposal scaling during warmup: deliberately absent, so kept draws come
  from a fixed kernel and the diagnostics remain valid for the kept chain.
