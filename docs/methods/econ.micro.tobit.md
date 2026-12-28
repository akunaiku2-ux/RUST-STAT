# Tobit regression

Method ID: `econ.micro.tobit`. Profiles: `neutral`, `spss`, `stata`.

Type-I censored normal regression at zero: coefficients with observed-information standard errors and sigma.

## When to use it

Use it when the response piles up at zero and the zeros are censored values of an underlying latent variable: expenditure with many non-buyers, hours worked with non-workers, or similar corners. OLS on such data is biased towards zero; the Tobit likelihood recovers the latent-index coefficients.

## Assumptions

- The latent variable is linear in the predictors with normal, homoskedastic errors; observed values are the latent variable censored below at zero.
- Estimation is maximum likelihood on the complete cases, with sigma parameterized in logs and standard errors from the observed information.
- Case weights are not supported; only lower censoring at zero is available.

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

The `coefficients` table lists each term with its estimate, observed-information standard error, z and p-value. The `summary` table reports n, the censored count and share, the log-likelihood, sigma and its delta-method standard error, the parameter count including sigma, and Newton iterations.

## References

- Tobin, J. (1958). Estimation of relationships for limited dependent variables. Econometrica, 26, 24. <https://doi.org/10.2307/1907382> Used for: The Tobit model: normal regression censored at zero.

## Verification

T2, compared with published values.

- Direct BFGS likelihood on anchor (n=300): beta 0.99104306, 1.61477355, -0.69422780, sigma 1.26406465, loglik -391.69374100, SE 0.08405068, 0.08938844, 0.08681745, se(sigma) 0.06426068; see docs/literature/econ-micro.md
