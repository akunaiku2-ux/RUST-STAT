# Linear combination of coefficients

Method ID: `econ.post.lincom`. Profiles: `neutral`, `spss`, `stata`.

A weighted linear combination of coefficient estimates with delta-method standard error.

## When to use it

Use it for a difference or weighted sum of coefficients that the model does not report directly: the difference of two group effects, a sum of slopes, or a contrast with known weights. List the columns in `terms`, give the matching weights in the `weights` option (comma-separated; empty means all ones), and use `intercept_weight` to include the constant.

## Assumptions

- The number of weights must equal the number of terms. A nonzero intercept weight requires a fitted intercept.
- The model (OLS by default, or logit, probit, Poisson) is refitted internally on the complete cases, and the covariance is the conventional one.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |
| Test terms | `terms` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Model | `model` | `ols`, `logit`, `probit`, `poisson` | `ols` |
| Weights | `weights` | text | empty |
| Intercept weight | `intercept_weight` | number | `0.0` |

## Output

The `coefficients` table repeats the underlying fit. The `combination` table reports the estimate, its standard error, z and p-value. The `summary` table reports n and the parameter count.

## References

- Wald, A. (1943). Tests of statistical hypotheses concerning several parameters when the number of observations is large. Transactions of the American Mathematical Society, 54, 426. <https://doi.org/10.1090/S0002-9947-1943-0012401-3> Used for: The Wald test of coefficient restrictions.

## Verification

T2, compared with published values.

- Manual w'b on statsmodels OLS/logit anchors (n=400): OLS 0.5\*const+2a-b = 0.70210972 (SE 0.10696562); logit a-d = 0.07136587 (SE 0.24088325); see docs/literature/econ-post.md
