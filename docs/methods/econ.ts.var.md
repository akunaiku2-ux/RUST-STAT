# Vector autoregression (VAR)

Method ID: `econ.ts.var`. Profiles: `neutral`, `spss`, `stata`.

Estimates VAR(p) equation by equation by OLS: coefficients with standard errors, the residual covariance matrix, and information criteria.

## When to use it

Use it to fit a vector autoregression: every variable regressed on lagged values of all variables and the deterministic terms, equation by equation by ordinary least squares, which is maximum likelihood for the Gaussian system. `variables` holds the endogenous series in the order used everywhere. `lags` fixes the order; 0 (the default) chooses it by BIC between 0 and `max_lag`. `trend` selects the deterministic terms (`c` constant default, `ct`, `t`, `ctt`, `n`).

## Assumptions

- Least squares equation by equation on a common sample is exact maximum likelihood here because every equation has the same regressors; standard errors use the degrees-of-freedom-corrected residual covariance times the inverse cross-product matrix.
- The reported information criteria use the maximum-likelihood residual covariance (divided by the number of observations), per the reference implementation.
- Perfectly collinear regressors are dropped and flagged; their coefficients are undefined.
- The series must be long enough for the chosen order and deterministic terms. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministics | `trend` | `c`, `ct`, `t`, `ctt`, `n` | `c` |
| Lags | `lags` | whole number, at least 0 | `0` |
| Maximum lag | `max_lag` | whole number, at least 0 | `0` |

## Output

- `coefficients`: one row per equation and term with the estimate and its standard error.
- `sigma`: the residual covariance matrix (degrees-of-freedom corrected), one row per entry.
- `fit`: one row with the lag order, the number of observations, the log-likelihood and the AIC, BIC, HQIC and FPE values.

## References

- Sims, C. A. (1980). Macroeconomics and reality. Econometrica, 48, 1-48. <https://doi.org/10.2307/1912017> Used for: The autoregression system and its lag-order criteria.

## Verification

T2, compared with published values.

- Stata VAR saved results via the statsmodels BSD test suite on diff-log macrodata (realgdp, realcons, realinv), order 2, constant: log-likelihood 1962.572126661708 (recomputed 1962.5708240443246), AIC -27.92943967967127, BIC -27.58301611618373, HQIC -27.78918768832157, FPE 7.421287668357018e-13, det sigma 6.01498432283e-13, 200 observations; see docs/literature/econ-ts.md
