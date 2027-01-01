# Power and sample size (C-208)

- Methods: `general.power.sample_size`, `power_analysis`, `power_ttest`, `power_anova`, `power_proportions`,
  `power_correlation`, `power_regression`, `sample_size_survey` (P2).
- Scope: planning calculations before data collection. These methods take no variables: every input is an option
  (an assumed effect, a supplied sample size, a target power, and the confidence level whose complement is the
  two-sided significance level `alpha`). The P3 methods (`power_chisq` and following) are not part of C-208.

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Citations | Crossref records | Cohen (1988) `10.4324/9780203771587`; Faul et al. (2007) `10.3758/BF03193146`; Faul et al. (2009) `10.3758/BRM.41.4.1149`; Lakens (2022) `10.1525/collabra.33267` |
| Citations reused from in-repo records | `ttest.md`, `sem-eval.md` | Cohen (1988) conventions for `d`, `f`, and `f^2` |
| Formulas | Cohen (1988) and Faul et al. (2007, 2009) as implemented by G*Power; Cochran (1977) for surveys | noncentral t/F power, Fisher-z correlation power, two-proportion z power, finite-population survey size |

The full texts of the cited articles were not read. Every anchor below was recomputed independently with SciPy
1.17 (`nct`, `ncf`, and normal inversions) and matches the classic tabulated values (for example 64 per group for
a two-sample t test with `d = 0.5`, `alpha = 0.05`, power 0.80).

## Formulas

All tests are two-sided. The `confidence_level` option (default 95%) gives `alpha = 1 - level/100`; the
`target_power` option (default 0.80) is the power the required sample size must reach. Every method reports the
achieved power at the supplied `sample_size` and the smallest integer sample size reaching the target; the
search doubles a bracket and bisects, using the monotonicity of power in the sample size, with a cap of
10,000,000. A zero effect has power `alpha` at every size and no finite required size.

- One-mean normal theory (`sample_size`, `power_analysis`): with standardised difference
  `d = difference / sd`, noncentrality `mu = |d| sqrt(n)`, critical value `z_{1-alpha/2}`, and power
  `P(Z > z_{1-alpha/2} - mu) + P(Z < -z_{1-alpha/2} - mu)`. The continuous size is
  `((z_{1-alpha/2} + z_{target})/|d|)^2`.
- t tests (`power_ttest`, exact noncentral t): one-sample `df = n-1`, `delta = |d| sqrt(n)`; two samples with
  equal groups `df = 2n-2`, `delta = |d| sqrt(n/2)` where `n` is the size per group. Power is the two-tail
  probability of the noncentral t beyond its central critical value.
- One-way ANOVA (`power_anova`): total size `N`, `k` groups, Cohen's `f`, `df1 = k-1`, `df2 = N-k`,
  noncentrality `lambda = N f^2`, power from the noncentral F at its central critical value. The total size is
  treated as divisible by `k` for the noncentrality (balanced planning); the required size is a total.
- Two proportions (`power_proportions`): equal groups of size `n`, `delta = |p2-p1|`,
  `pbar = (p1+p2)/2`, null standard error `SE0 = sqrt(2 pbar(1-pbar)/n)` for the critical value and alternative
  standard error `SE1 = sqrt((p1(1-p1)+p2(1-p2))/n)` for the power
  `Phi((delta - z SE0)/SE1) + Phi((-delta - z SE0)/SE1)`.
- Correlation (`power_correlation`): Fisher `zeta = atanh(rho)`, normal power with `mu = |zeta| sqrt(n-3)`;
  the continuous size is `((z_{1-alpha/2}+z_{target})/|zeta|)^2 + 3`.
- Multiple regression (`power_regression`): overall `R^2` test with `p` predictors, total size `N`,
  `f^2 = R^2/(1-R^2)`, `df1 = p`, `df2 = N-p-1`, `lambda = f^2 N`, power from the noncentral F.
- Survey proportion (`sample_size_survey`): for anticipated proportion `p` and margin `e` at the chosen
  confidence level, `n0 = z^2 p(1-p)/e^2`, inflated by the design effect and divided by the expected response
  rate; with a finite population `N_pop` the respondent size uses the finite-population correction
  `n = n0 N_pop/(n0 + N_pop - 1)` before inflation. `population = 0` means an infinite population. The achieved
  margin reported at the rounded size inverts the same formula.

## Interpretation rules

- The supplied `sample_size` is per group for the two-sample t design and for two proportions, and a total for
  the one-mean, one-sample t, ANOVA, correlation, and regression designs.
- Effects are planning assumptions, not estimates: `d`, `f`, and `f^2` are Cohen's standardised sizes, and
  `difference`/`sd` enter only through their ratio in the normal-theory methods.
- Required sizes are exact for the stated distributions (noncentral t/F) or normal approximations where named;
  the normal-theory entries are the large-sample planning versions of the exact t entry.

## Output

Each method reports one table `power` with one row: the supplied size (and design inputs such as groups,
predictors, or the two proportions), achieved power, required sample size at the target power, the critical
value, and the noncentrality and degrees of freedom where the design has them. The survey method reports the
required size, the target margin, the achieved margin at that size, and the normal quantile used. Invalid
inputs (a zero effect, a supplied size too small for the degrees of freedom, proportions outside (0, 1), a
required size above the search cap) leave the row undefined with a reason.

## Anchors (alpha = 0.05, target power 0.80)

One-mean z with `d = 0.5`: required `n = 32` (continuous 31.396), power at 30 is 0.781908.
Two-sample t with `d = 0.5`: required 64 per group, power at 64 is 0.801460; one-sample t: required 34, power
at 30 is 0.753965. ANOVA with `f = 0.25`, `k = 3`: required total 158, power at 60 is 0.374431. Proportions
0.5 against 0.6: required 388 per group (continuous 387.339), power at 64 is 0.205022. Correlation `rho = 0.3`:
required 85 (continuous 84.928), power at 85 is 0.800346. Regression `f^2 = 0.15`, `p = 3`: required total 77,
power at 50 is 0.582130. Survey `p = 0.5`, margin 0.05 at 95%: required 385 (infinite population); with
`N_pop = 10,000`: required 370, achieved margin 0.049998. These literals are asserted in the suite.
