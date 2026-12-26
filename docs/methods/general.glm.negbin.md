# Negative binomial regression

Method ID: `general.glm.negbin`. Profiles: `neutral`, `spss`, `stata`.

Negative binomial (NB2) regression with log link on complete cases: coefficients with standard errors, z statistics, p-values, confidence intervals, incidence rate ratios, the dispersion parameter theta, deviance, and fitted values.

## When to use it

Use it to model an overdispersed count response whose expected value depends multiplicatively on numeric predictors. Put the count through `response` and the predictors through `predictors`. The `coefficients` table gives every term with its standard error, z statistic, p-value, confidence interval and incidence rate ratio at the `confidence_level`. The `summary` table reports the log-likelihood, AIC, deviances, Pearson dispersion and the dispersion parameter theta, and `cases_rows` lists the observed count and fitted mean of every complete case.

## Assumptions

- Only complete cases are used; a case counts when the response and every predictor are present.
- The response must consist of non-negative integer counts; other values make the fit of that group undefined.
- By default an intercept is fitted; set `intercept` to `false` to fit the means through the origin.
- The NB2 model assumes variance mu + mu^2/theta; larger theta means less overdispersion and the Poisson model is the limit as theta grows.
- When the data are underdispersed the likelihood increases toward theta = infinity, no finite maximiser exists, and every fit cell of the group is undefined.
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
- `summary`: the number of cases, the residual degrees of freedom, the log-likelihood, the null log-likelihood, the AIC, the residual and null deviances, the Pearson dispersion, theta and its standard error.
- `cases_rows`: the observed count and the fitted mean of every complete case.

## References

- Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models. Journal of the Royal Statistical Society A, 135, 370-384. <https://doi.org/10.2307/2344614> Used for: Linear and logit regression in the generalized linear model frame.
- Lawless, J. F. (1987). Negative binomial and mixed Poisson regression. Canadian Journal of Statistics, 15, 209-225. <https://doi.org/10.2307/3314912> Used for: Negative binomial regression with dispersion parameter theta.

## Verification

T2, compared with published values.

- R glm.nb(count ~ spray, InsectSprays) as printed: intercept 2.67415 with standard error 0.09334, theta 28.0995 with standard error 17.7, null deviance 313.444, AIC 374.22; see docs/literature/glm.md
