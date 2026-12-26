# Linear mixed model

Method ID: `general.mixed.lmm`. Profiles: `neutral`, `spss`, `stata`.

Linear mixed model with a random intercept (and optional random slope) per group on complete cases: fixed effects with standard errors and t ratios, variance components, and conditional modes of the random effects.

## When to use it

Use it to model a numeric response whose mean depends on numeric predictors while cases from one grouping level share a random intercept (and optionally a random slope). Put the response through `response`, the predictors through `predictors`, the grouping variable through `grouping`, and optionally one predictor through `random_slope`. The `coefficients` table gives every fixed effect with its standard error and t ratio, `variance_components` reports the random-effect and residual variances, `random_effects` lists the conditional mode of every group, and `summary` reports the residual standard deviation and the (restricted) likelihood criterion.

## Assumptions

- Only complete cases are used; a case counts when the response, every predictor, the grouping variable and the random-slope variable (when given) are present.
- The response and the predictors must be numeric; the grouping variable is categorical.
- By default a fixed intercept is fitted; set `intercept` to `false` to omit it. A random intercept per group is always fitted.
- Variance components are estimated by REML by default; set `method` to `ml` for maximum likelihood estimates.
- An exactly collinear fixed design, a singular system or non-convergence makes every fit cell of the split group undefined. (Split groups are the by-groups of the request, not the levels of the grouping variable.)
- Case weights are not supported.
- At a boundary fit a variance component is zero and the intercept-slope correlation is undefined.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |
| Grouping | `grouping` | 1 | any | any |
| Random slope | `random_slope` | 0 to 1, optional | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Estimation method | `method` | `reml`, `ml` | `reml` |

## Output

- `cases`: complete cases used and cases left out.
- `coefficients`: one row per fixed term (the intercept first, when fitted) with its estimate, standard error and t ratio.
- `variance_components`: the random-intercept variance, the random-slope variance and correlation (when a slope is requested) and the residual variance, each with its standard deviation.
- `random_effects`: the conditional mode of the random intercept (and slope) of every grouping level.
- `summary`: the number of cases and groups, the residual standard deviation, the minimised criterion, the log-likelihood at the estimates, and the optimiser iteration count.

## References

- Laird, N. M., & Ware, J. H. (1982). Random-effects models for longitudinal data. Biometrics, 38, 963-974. <https://doi.org/10.2307/2529876> Used for: Random-effects models for longitudinal data; profile likelihood.
- Bates, D., Mächler, M., Bolker, B., & Walker, S. (2015). Fitting linear mixed-effects models using lme4. Journal of Statistical Software, 67(1). <https://doi.org/10.18637/jss.v067.i01> Used for: The lme4 parameterisation and printed values on sleepstudy.

## Verification

T2, compared with published values.

- lme4 lmer(Reaction ~ Days + (1 + Days \| Subject), sleepstudy) as printed: REML criterion 1743.628, random-effect variances 612.09 and 35.07 with correlation 0.066, residual variance 654.94, fixed effects 251.405 and 10.467 with standard errors 6.825 and 1.546; intercept-only fit REML criterion 1786.465 with variances 1378.2 and 960.5; see docs/literature/mixed.md
