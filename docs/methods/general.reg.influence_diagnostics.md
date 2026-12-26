# Regression influence diagnostics

Method ID: `general.reg.influence_diagnostics`. Profiles: `neutral`, `spss`, `stata`.

Leave-one-out deletion diagnostics of a least-squares regression: leverage, externally Studentized residuals, and Cook's distance per case.

## When to use it

Use it, with the same `response`, `predictors` and `intercept` as ordinary least squares, to find the cases that pull the fit towards themselves. The `diagnostics` table gives, per complete case, its leverage, its externally Studentized residual and its Cook's distance; cases with a large Cook's distance change the coefficients noticeably when left out.

## Assumptions

- Only complete cases are used; a case counts when the response and every predictor are present.
- The response and the predictors must be numeric, and the regression must be estimable; aliased columns are dropped as in ordinary least squares.
- The externally Studentized residual needs at least two residual degrees of freedom, and every influence quantity is undefined for a case whose leverage is one.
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

## Output

- `cases`: complete cases used and cases left out.
- `summary`: the number of cases, the rank of the design, the residual degrees of freedom and the residual standard error of the underlying regression.
- `diagnostics`: one row per complete case with its fitted value, residual, leverage, externally Studentized residual and Cook's distance.

## References

- Cook, R. D. (1977). Detection of influential observation in linear regression. Technometrics, 19, 15-18. <https://doi.org/10.1080/00401706.1977.10489493> Used for: Cook's distance and case influence measures.
- Belsley, D. A., Kuh, E., & Welsch, R. E. (1980). Regression Diagnostics: Identifying Influential Data and Sources of Collinearity. Wiley. <https://doi.org/10.1002/0471725153> Used for: Condition indices and variance decomposition proportions for collinearity.

## Verification

T3, compared with a second implementation that uses another algorithm.

- statsmodels OLSInfluence on the mtcars fit mpg ~ wt + hp compared case by case; see docs/literature/reg.md
