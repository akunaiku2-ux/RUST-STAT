# Marginal effects

Method ID: `econ.micro.margins`. Profiles: `neutral`, `spss`, `stata`.

Average or at-the-mean marginal effects after an OLS, logit, probit, or Poisson model: dydx or eyex with delta-method standard errors.

## When to use it

Use it to translate a fitted OLS, logit, probit or Poisson model into effects on the response scale: after a binary model the coefficients are log-odds, and marginal effects put them back into probability points; after Poisson they become expected-count changes. Choose `at` for average effects over the sample or effects at the column means, and `method` for unit changes (dydx) or elasticities (eyex).

## Assumptions

- Only numeric predictors are supported; following the statsmodels default, binary predictors are treated as continuous and enter through the analytic derivative (there is no discrete-change option).
- Effects are analytic derivatives combined with delta-method standard errors from the full parameter covariance, matching statsmodels get_margeff up to finite differencing of the gradient.
- The model is refitted internally on the complete cases; for logit and probit the response must be 0 or 1.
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
| Model | `model` | `logit`, `probit`, `poisson`, `ols` | `logit` |
| At | `at` | `average`, `mean` | `average` |
| Method | `method` | `dydx`, `eyex` | `dydx` |

## Output

The `margins` table lists one row per non-intercept predictor with the effect, its delta-method standard error, z and p-value. The `coefficients` table repeats the underlying fit for reference. The `summary` table reports n, the parameter count, the mean fitted value, and flags for at-the-mean and eyex.

## References

- Bartus, T. (2005). Estimation of marginal effects using margeff. The Stata Journal, 5, 309. <https://doi.org/10.1177/1536867X0500500303> Used for: Average marginal effects and the delta method for binary-response models.

## Verification

T2, compared with published values.

- statsmodels get\_margeff on anchor (n=400): logit beta -0.22228477, 0.79439418, -0.42437746, 0.72302831, overall dydx 0.16818736, -0.08984825, 0.15307794 (SE 0.02233870, 0.02198012, 0.04456239); Poisson overall dydx 0.29962253, 0.24262587, 0.16944234; see docs/literature/econ-micro.md
