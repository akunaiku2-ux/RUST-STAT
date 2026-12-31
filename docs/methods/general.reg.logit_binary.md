# Binary logistic regression

Method ID: `general.reg.logit_binary`. Profiles: `neutral`, `spss`, `stata`.

Binary logistic regression of the last response category on numeric predictors with no predictor-side intercept: coefficients with standard errors, z statistics, confidence intervals, and odds ratios.

## When to use it

Use it to model the probability of the last category of a two-category response from numeric predictors. The last category is the modelled event, and an intercept is always fitted on the predictor side. The `coefficients` table gives every estimate with its standard error, z statistic, p-value, confidence interval and odds ratio, and `cases_rows` lists the observed category and fitted probability of every complete case.

## Assumptions

- Only complete cases are used; a case counts when the response and every predictor are present.
- The response supplies exactly two categories, ordered as they appear in the data; the predictors must be numeric.
- When the predictors separate the categories, no finite maximum likelihood estimates exist and the fit is undefined, as it is when the information matrix is singular.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: complete cases used and cases left out.
- `coefficients`: one row per term (the intercept first) with the modelled event, its estimate, standard error, z statistic, p-value, confidence interval and odds ratio.
- `summary`: the number of cases and categories, the log-likelihood, the intercept-only log-likelihood, the AIC, McFadden's pseudo R-squared and the likelihood ratio statistic.
- `cases_rows`: the observed category and the fitted probability of the modelled event for every complete case.

## References

- Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models. Journal of the Royal Statistical Society A, 135, 370-384. <https://doi.org/10.2307/2344614> Used for: Linear and logit regression in the generalized linear model frame.
- Albert, A., & Anderson, J. A. (1984). On the existence of maximum likelihood estimates in logistic regression models. Biometrika, 71, 1-10. <https://doi.org/10.1093/biomet/71.1.1> Used for: Separation and the non-existence of finite maximum likelihood estimates.

## Verification

T2, compared with published values.

- R glm(am ~ disp + hp, mtcars, family = binomial) as printed: coefficients 1.40342, -0.09518, 0.12170 with standard errors 1.36757, 0.04800, 0.06777; recomputed with statsmodels 0.15.0 (P-102); see docs/literature/reg.md
