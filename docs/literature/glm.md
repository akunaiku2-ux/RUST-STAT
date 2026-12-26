# Count generalized linear models (C-114 specification)

- Status: specification completed 2026-12-26 before implementation (B.3).
- Methods, in A.8 order: `general.glm.poisson`, `general.glm.negbin` (both P1).

## Search log (2026-12-26)

| Purpose | Source opened | Verified |
|---|---|---|
| GLM frame | R manual `glm` | iteratively reweighted least squares; the Poisson family uses the log link by default; deviance, Pearson chi-squared and AIC are reported |
| Poisson definition | R manual `glm` with `family = poisson` | mean model log(mu) = x'b; variance equal to the mean; fitted values are expected counts |
| Printed Poisson values | R `glm(count ~ spray, InsectSprays, family = poisson)` as printed in the UC Davis DataLab regression workshop | intercept 2.67415 (SE 0.07581, z 35.274), sprayB 0.05588 (0.10574, z 0.528, p 0.597); null deviance 409.041 on 71 df, residual deviance 98.329 on 66 df, AIC 376.59 |
| Negative binomial definition | R manual `glm.nb` (MASS) | alternating fits: for fixed theta the GLM is fitted by `glm()`; for fixed means theta is estimated by score and information iterations; var = mu + mu^2/theta; SE of theta from the observed information; `twologlik` is twice the log-likelihood |
| Printed NB values | R `glm.nb(count ~ spray, InsectSprays)` as printed in the same workshop | intercept 2.67415 (SE 0.09334, z 28.649); theta 28.0995 (SE 17.7); null deviance 313.444 on 71 df, AIC 374.22 |
| Citations | `methods-bibliography.md` (C-113 to C-118 section) | Nelder & Wedderburn (1972) for the GLM frame; Lawless (1987) for negative binomial regression |

Prototype computations (Python/statsmodels, a second implementation using
different algorithms) were used only to check readings of printed values and
are not evidence for the printed anchors above and are not committed.

## Shared conventions

- One numeric `response` variable (the count) and one or more numeric
  `predictors`; an intercept is fitted unless the `intercept` option is
  `false`, as in `general.reg.ols`.
- Complete cases only: a case counts when the response and every predictor
  are present (listwise). Split groups behave as in `general.reg`.
- The response of the complete cases must consist of non-negative integers.
  A negative or non-integer complete-case count makes every fit cell of that
  group undefined with that reason.
- Case weights are not supported: a group with a weight other than 1 makes
  every fit cell undefined with that reason, as in `general.reg`.
- Estimation is Newton-Raphson with step halving on the observed information,
  reusing the maximiser of `general.reg`. A singular information matrix, a
  rejected step or 100 iterations without convergence (gradient tolerance
  1e-10, step tolerance 1e-13) make every fit cell of the group undefined.
  Aliased (exactly collinear) predictors therefore make the whole fit
  undefined, as in the logit methods; coefficients are not partially reported.
- Coefficient cells carry the estimate, its standard error from the inverse
  observed information, the z statistic, the two-sided normal p-value, a
  confidence interval at the `confidence_level` (default 95%), and the
  exponentiated estimate (incidence rate ratio): `IRR = exp(estimate)`.
- The `cases` table (complete cases used, cases left out) comes first in
  every method.

## Poisson regression (`general.glm.poisson`)

- Model: Y ~ Poisson(mu), log(mu) = x'b. The log-likelihood includes the
  `-lgamma(y + 1)` term so that deviances and the AIC are on the usual scale.
- Tables:
  - `coefficients`: one row per term (the intercept first, when fitted) with
    estimate, standard error, z, p, confidence bounds and IRR.
  - `summary`: one row per group with n, residual degrees of freedom
    (n - rank formula from the fitted terms), log-likelihood, the
    intercept-only (or mean-only, without intercept) log-likelihood, AIC,
    residual deviance, null deviance and the Pearson dispersion
    (Pearson chi-squared over residual degrees of freedom; undefined when
    the residual degrees of freedom are zero).
  - `cases_rows`: per complete case, its dataset case number, the observed
    count and the fitted mean.
- Deviance: 2 * sum over cases of y*log(y/mu) - (y - mu), with the first term
  zero when y is zero. The null deviance uses the fitted means of the
  intercept-only model (or the single mean ȳ without intercept).

## Negative binomial regression (`general.glm.negbin`)

- Model: Y ~ NB2 with mean mu = exp(x'b) and variance mu + mu^2/theta;
  theta > 0 is estimated jointly with b. The parameterisation follows MASS
  `glm.nb` and Lawless (1987): larger theta means less overdispersion, and
  the Poisson model is the limit as theta grows.
- Estimation: joint Newton-Raphson on (b, log theta) with analytic gradient
  and observed information, starting from the Poisson fit with a moment
  estimate of theta at the Poisson means (sum of squared means over the
  excess dispersion, capped to [0.001, 10000]); when that start does not
  converge the fit is retried from theta = 1. (At theta = 1 the observed
  information can be indefinite on mildly overdispersed data; the moment
  start keeps the path positive definite. When the likelihood increases
  toward theta = infinity, as on underdispersed data, no finite maximiser
  exists and the fit is undefined.)
  Standard errors come from the inverse observed information at the optimum;
  the theta standard error is reported on the theta scale by the delta
  method: SE(theta) = theta * SE(log theta).
- Tables: as for Poisson, plus `theta` and `theta_se` columns in `summary`.
  The deviance is 2 * sum of y*log(y/mu) - (y + theta)*log((y + theta) /
  (mu + theta)), with the first term zero when y is zero. Deviance and null
  deviance both use the fitted theta (the R `glm.nb` convention, confirmed
  by the printed null deviance 313.444 for InsectSprays); the null means are
  the intercept-only fitted means (the sample mean of the counts). The null
  log-likelihood is that of the intercept-only NB fit with its own theta.
- When the Poisson fit does not exist, the NB fit does not either.

## Edge cases

- No complete cases, weighted cases, non-count responses, singular designs
  and non-convergence: every fit cell of the group is undefined with the
  reason; `cases` still reports the counts.
- A group whose counts are all equal fits mu constant; with an intercept the
  slopes are unidentified only through collinearity with the intercept, which
  the singular-information rule covers.
- Zero residual degrees of freedom: dispersion is undefined; coefficients,
  deviances and likelihoods are still reported when the fit exists.

## References

- Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models.
  Journal of the Royal Statistical Society A, 135, 370-384.
  <https://doi.org/10.2307/2344614>
- Lawless, J. F. (1987). Negative binomial and mixed Poisson regression.
  Canadian Journal of Statistics, 15, 209-225.
  <https://doi.org/10.2307/3314912>
