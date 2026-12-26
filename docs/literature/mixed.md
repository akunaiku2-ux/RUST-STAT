# Linear mixed models (C-115 specification)

- Status: specification completed 2026-12-26 before implementation (B.3).
- Methods, in A.8 order: `general.mixed.lmm` (P1).

## Search log (2026-12-26)

| Purpose | Source opened | Verified |
|---|---|---|
| LMM definition | Bates, Mächler, Bolker & Walker (2015), "Fitting Linear Mixed-Effects Models Using lme4", JSS 67(1) | y = Xb + Zb + e with b ~ N(0, G), e ~ N(0, sigma^2 I); the sleepstudy example fits `Reaction ~ Days + (1 + Days \| Subject)` |
| Printed slope-model values | lme4 reference page for `lmer` (lme4.github.io) and the JSS paper text | REML criterion 1743.628; random-effect variances 612.09 (intercept), 35.07 (Days), correlation 0.066; residual variance 654.94; fixed effects 251.405 (SE 6.825) and 10.467 (SE 1.546); 180 observations, 18 subjects |
| Printed intercept-only values | lme4 `lmer` examples as reproduced in the UMich mixed-models tutorial | REML criterion 1786.465; subject variance 1378.2 (SD 37.12); residual variance 960.5 (SD 30.99); fixed effects 251.4051 (SE 9.7467) and 10.4673 (SE 0.8042) |
| REML principle | Laird & Ware (1982), "Random-Effects Models for Longitudinal Data", Biometrics 38 | restricted likelihood profiles out the fixed effects; variance components are estimated from error contrasts |
| Citations | `methods-bibliography.md` (C-113 to C-118 section) | Laird & Ware (1982) for the random-effects model; Bates et al. (2015) for the lme4 parameterisation and printed values |

Prototype computations (Python/scipy and statsmodels, second implementations
using different algorithms) were used only to check readings of printed
values and are not evidence for the printed anchors above and are not
committed.

## Model (`general.mixed.lmm`)

- Model: y = X*beta + Z*b + e, with random effects b_i ~ N(0, G) independent
  across the levels i of one grouping variable, and e ~ N(0, sigma^2 I).
  Cases in group i share the marginal covariance
  V_i = Z_i G Z_i' + sigma^2 I.
- Fixed part: one numeric `response`, one or more numeric `predictors`, and
  an intercept unless the `intercept` option is `false`, as in
  `general.reg.ols`.
- Random part: a random intercept per level of the `grouping` variable is
  always fitted. The optional `random_slope` role names at most one
  predictor whose coefficient also varies by group; its covariance with the
  random intercept is estimated (unstructured 2x2 G).
- Estimation: profile (restricted) likelihood. Writing the group covariance as sigma^2 times a relative matrix Lambda,
  the relative covariance Lambda is estimated by maximising the profile
  REML criterion (default) or the profile ML criterion (`method` option),
  the residual variance sigma^2 is profiled out in closed form, and beta is
  the generalised least squares estimate at the optimum. Standard errors of
  beta come from (X'V^{-1}X)^{-1} at the optimum; as in lme4 no p-values are
  reported for the fixed effects, only the estimate, its standard error and
  the t ratio.
- Optimisation: Nelder-Mead on the log-Cholesky parameters of Lambda
  (one parameter for a random intercept, three for intercept plus slope),
  starting from Lambda = I (resp. lambda = 1). The candidate
  random-intercept-only fit and the boundary candidate with zero group
  variance are also evaluated, and the candidate with the best criterion is
  reported; this keeps boundary optima (a variance component at zero)
  attainable. Non-convergence, a singular (X'V^{-1}X), or no complete cases
  make every fit cell of the group undefined with the reason.
- Complete cases only: a case counts when the response, every predictor and
  the grouping variable are present (listwise). Case weights are not
  supported. Split groups behave as in `general.reg`.
- The `cases` table (complete cases used, cases left out) comes first.

## Tables

- `coefficients`: one row per fixed term (the intercept first, when fitted)
  with estimate, standard error and t ratio.
- `variance_components`: the random-intercept variance, the random-slope
  variance and their correlation (when a slope is fitted and both variances
  are positive; undefined at a boundary fit), and the residual variance,
  each with its standard deviation where lme4 reports one.
- `random_effects`: per grouping level, the conditional modes (BLUPs) of
  the random intercept and, when fitted, of the random slope.
- `summary`: per split group, the number of cases, the number of groups,
  the residual standard deviation sigma, the maximised (restricted)
  log-likelihood on the criterion scale lme4 prints (the "REML criterion"
  is -2 times the restricted log-likelihood for REML fits), the ordinary
  log-likelihood at the estimates, and the optimiser iteration count.

## Edge cases

- A single group, or a group whose cases are all in one level: the random
  variance is unidentified; the boundary candidate (zero group variance)
  is the reported fit when it attains the best criterion.
- Zero residual degrees of freedom (n <= rank of X): the profile criterion
  is singular; the fit is undefined.
- A random slope that is constant within every group is aliased with the
  random intercept; the criterion then has a flat ridge and the reported
  split between the two variances is arbitrary. The fit is still reported.

## References

- Laird, N. M., & Ware, J. H. (1982). Random-effects models for longitudinal
  data. Biometrics, 38, 963-974. <https://doi.org/10.2307/2529876>
- Bates, D., Mächler, M., Bolker, B., & Walker, S. (2015). Fitting linear
  mixed-effects models using lme4. Journal of Statistical Software, 67(1).
  <https://doi.org/10.18637/jss.v067.i01>
