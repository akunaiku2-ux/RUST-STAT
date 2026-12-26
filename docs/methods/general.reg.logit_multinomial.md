# Multinomial logistic regression

Method ID: `general.reg.logit_multinomial`. Profiles: `neutral`, `spss`, `stata`.

Multinomial logistic regression with the first observed category as reference: one coefficient set per remaining category, with the fitted probability of every case.

## When to use it

Use it to model an unordered response with three or more categories from numeric predictors. The first category present among the complete cases is the reference, and `coefficients` gives one set of estimates (with standard errors, z statistics, p-values, confidence intervals and odds ratios against the reference) for every other category. The `probabilities` table gives the fitted probability of every category for every complete case.

## Assumptions

- Only complete cases are used; a case counts when the response and every predictor are present.
- The response supplies at least three categories; the predictors must be numeric, and an intercept is fitted for every non-reference category.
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
- `coefficients`: one row per category and term (the intercept first) with its estimate, standard error, z statistic, p-value, confidence interval and odds ratio against the reference category.
- `summary`: the number of cases and categories, the log-likelihood, the class-proportions-only log-likelihood, the AIC, McFadden's pseudo R-squared and the likelihood ratio statistic.
- `probabilities`: the observed category and the fitted probability of every category for every complete case.

## References

- Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models. Journal of the Royal Statistical Society A, 135, 370-384. <https://doi.org/10.2307/2344614> Used for: Linear and logit regression in the generalized linear model frame.
- Albert, A., & Anderson, J. A. (1984). On the existence of maximum likelihood estimates in logistic regression models. Biometrika, 71, 1-10. <https://doi.org/10.1093/biomet/71.1.1> Used for: Separation and the non-existence of finite maximum likelihood estimates.

## Verification

T3, compared with a second implementation that uses another algorithm.

- statsmodels MNLogit on a recorded three-class fixture compared coefficient by coefficient; see docs/literature/reg.md
