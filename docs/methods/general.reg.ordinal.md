# Ordinal regression

Method ID: `general.reg.ordinal`. Profiles: `neutral`, `spss`, `stata`.

Proportional-odds ordinal logistic regression: logit P(Y \<= j) = theta\_j - x'b with increasing thresholds, one predictor coefficient set, and the fitted probability of every case.

## When to use it

Use it to model an ordered response with three or more categories from numeric predictors. The proportional-odds model fits one coefficient set for all cut points: a positive coefficient shifts probability towards higher categories. The `thresholds` table gives the increasing cut points between adjacent categories, and `probabilities` gives the fitted probability of every category for every complete case.

## Assumptions

- Only complete cases are used; a case counts when the response and every predictor are present.
- The response supplies at least three categories in their order; the predictors must be numeric and carry no intercept, because the thresholds hold the intercepts.
- The proportional-odds assumption gives one coefficient set for all cut points. When the predictors separate the categories, no finite maximum likelihood estimates exist and the fit is undefined, as it is when the information matrix is singular.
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
- `coefficients`: one row per predictor with its estimate, standard error, z statistic, p-value, confidence interval and odds ratio.
- `thresholds`: one row per boundary between adjacent categories with the threshold estimate and its standard error.
- `summary`: the number of cases and categories, the log-likelihood, the class-proportions-only log-likelihood, the AIC, McFadden's pseudo R-squared and the likelihood ratio statistic.
- `probabilities`: the observed category and the fitted probability of every category for every complete case.

## References

- McCullagh, P. (1980). Regression models for ordinal data. Journal of the Royal Statistical Society B, 42, 109-127. <https://doi.org/10.1111/j.2517-6161.1980.tb01109.x> Used for: The proportional-odds model for ordinal responses.
- Albert, A., & Anderson, J. A. (1984). On the existence of maximum likelihood estimates in logistic regression models. Biometrika, 71, 1-10. <https://doi.org/10.1093/biomet/71.1.1> Used for: Separation and the non-existence of finite maximum likelihood estimates.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent Newton fit on a recorded three-class fixture cross-checked against statsmodels OrderedModel (identical log-likelihood); see docs/literature/reg.md
