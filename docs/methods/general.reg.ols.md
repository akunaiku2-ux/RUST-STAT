# Ordinary least squares regression

Method ID: `general.reg.ols`. Profiles: `neutral`, `spss`, `stata`.

Ordinary least squares linear regression on complete cases: coefficients with standard errors, t statistics, p-values, confidence intervals, R-squared, and residuals.

## When to use it

Use it to express a numeric response as a linear combination of numeric predictors. Put the response through `response` and the predictors through `predictors`. The `coefficients` table gives every estimate with its standard error, t statistic, p-value and confidence interval at the `confidence_level`. The `summary` table reports the residual standard error, R-squared and the overall F test, and `residuals` lists the fitted value and residual of every complete case.

## Assumptions

- Only complete cases are used; a case counts when the response and every predictor are present.
- The response and the predictors must be numeric. By default an intercept is fitted; set `intercept` to `false` for a regression through the origin.
- A predictor that is an exact linear combination of the others is aliased: its coefficient is undefined and the remaining coefficients are those of the reduced model.
- Standard errors, t statistics and the F test assume independent cases with constant error variance; the t and F p-values also assume normal errors.
- Case weights are not supported.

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
- `coefficients`: one row per term (the intercept first, when fitted) with its estimate, standard error, t statistic, p-value and confidence interval.
- `summary`: the number of cases, the rank of the design, the residual degrees of freedom, the residual sum of squares, the residual standard error, R-squared (centred with an intercept, uncentred without), its adjusted form, and the overall F statistic with its p-value.
- `residuals`: the fitted value and the residual of every complete case.

## References

- Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models. Journal of the Royal Statistical Society A, 135, 370-384. <https://doi.org/10.2307/2344614> Used for: Linear and logit regression in the generalized linear model frame.

## Verification

T2, compared with published values.

- R lm(mpg ~ wt + hp, mtcars) as printed: coefficients 37.22727012, -3.87783074, -0.03177295 with standard errors 1.59878754, 0.63273349, 0.00902971; recomputed with statsmodels 0.15.0 (P-102); see docs/literature/reg.md
