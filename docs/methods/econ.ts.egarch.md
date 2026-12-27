# EGARCH model

Method ID: `econ.ts.egarch`. Profiles: `neutral`, `spss`, `stata`.

Estimates an EGARCH(p,o,q) model by Gaussian maximum likelihood: the log conditional variance follows lagged \|z\| and z terms and lagged log variances.

## When to use it

Use it like `econ.ts.garch` when you want asymmetry and a log-variance formulation: in an EGARCH(p,o,q) model (defaults 1,1,1) the log conditional variance follows lagged absolute standardised shocks, lagged signed shocks (the `gamma` asymmetry terms, so positive and negative shocks of the same size move the variance differently) and lagged log variances. Because the variance is exponentiated, no positivity constraints are needed and forecasts cannot go negative.

## Assumptions

- Estimation maximises the Gaussian log-likelihood with a multi-start Nelder-Mead search and BFGS polish under the persistence constraint sum(beta) < 1; the log variance is capped at the reference bound before exponentiation, and standard errors come from the numerical Hessian.
- The recursion starts from the same fixed backcast as `econ.ts.garch`: pre-sample standardised-shock terms are omitted and pre-sample log variances take the log backcast.
- A negative gamma means negative shocks raise volatility more than positive ones (the leverage pattern); a gamma near zero means symmetry.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| p | `p` | whole number, at least 0 | `1` |
| o | `o` | whole number, at least 0 | `1` |
| q | `q` | whole number, at least 0 | `1` |
| Mean | `mean` | `constant`, `zero` | `constant` |

## Output

- `coefficients`: one row per parameter (`const` for the mean, `omega`, `alpha1`..., `gamma1`..., `beta1`...) with the estimate, standard error, z and p-value.
- `fit`: one row with the log-likelihood, AIC, BIC, the number of observations and parameters.
- `variance`: one row per observation with the fitted conditional variance.

## References

- Nelson, D. B. (1991). Conditional heteroskedasticity in asset returns: A new approach. Econometrica, 59, 347-370. <https://doi.org/10.2307/2938260> Used for: The EGARCH log-variance model.

## Verification

T2, compared with published values.

- arch EGARCH(1,1,1) on 100\*diff-log realgdp (n=202): mu 0.85478153, omega -0.05251856, alpha1 0.48012854, gamma1 -0.15456501, beta1 0.86292913, log-likelihood -240.64338283817273; see docs/literature/econ-ts.md
