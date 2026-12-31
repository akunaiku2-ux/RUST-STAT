# Poisson regression

Method ID: `general.glm.poisson`. Profiles: `neutral`, `spss`, `stata`.

Poisson regression with log link on complete cases: coefficients with standard errors, z statistics, p-values, confidence intervals, incidence rate ratios, deviance, and fitted values.

## When to use it

Use it to model a count response whose expected value depends multiplicatively on numeric predictors. Put the count through `response` and the predictors through `predictors`. The `coefficients` table gives every term with its standard error, z statistic, p-value, confidence interval and incidence rate ratio at the `confidence_level`. The `summary` table reports the log-likelihood, AIC, deviances and the Pearson dispersion, and `cases_rows` lists the observed count and fitted mean of every complete case.

## Assumptions

- Only complete cases are used; a case counts when the response and every predictor are present.
- The response must consist of non-negative integer counts; other values make the fit of that group undefined.
- By default an intercept is fitted; set `intercept` to `false` to fit the means through the origin.
- Poisson regression assumes the variance of a count equals its mean; overdispersed counts are better served by `general.glm.negbin`.
- An exactly collinear design, a singular information matrix or non-convergence makes every fit cell of the group undefined.
- Case weights are not supported.
- The Pearson dispersion is undefined when there are no residual degrees of freedom.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: complete cases used and cases left out.
- `coefficients`: one row per term (the intercept first, when fitted) with its estimate, standard error, z statistic, p-value, confidence interval and incidence rate ratio.
- `summary`: the number of cases, the residual degrees of freedom, the log-likelihood, the null log-likelihood, the AIC, the residual and null deviances, and the Pearson dispersion.
- `cases_rows`: the observed count and the fitted mean of every complete case.

## References

- Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models. Journal of the Royal Statistical Society A, 135, 370-384. <https://doi.org/10.2307/2344614> Used for: Linear and logit regression in the generalized linear model frame.

## Verification

T2, compared with published values.

- R glm(count ~ spray, InsectSprays, family = poisson) as printed: coefficients 2.67415 and 0.05588 with standard errors 0.07581 and 0.10574, null deviance 409.041 on 71 df, residual deviance 98.329 on 66 df, AIC 376.59; recomputed with statsmodels 0.15.0 (P-102); see docs/literature/glm.md
