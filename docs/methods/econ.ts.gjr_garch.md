# GJR-GARCH model

Method ID: `econ.ts.gjr_garch`. Profiles: `neutral`, `spss`, `stata`.

Estimates a GJR-GARCH(p,o,q) model by Gaussian maximum likelihood: the GARCH conditional variance plus an asymmetry term for negative errors.

## When to use it

Use it like `econ.ts.garch` when bad news should move volatility more than good news: a GJR-GARCH(p,o,q) model (defaults 1,1,1) adds asymmetry terms gamma_j times the squared error when the lagged error is negative, on top of the symmetric ARCH terms. A positive gamma is the leverage effect; gamma constrained at or above minus the matching alpha keeps the variance positive after negative shocks.

## Assumptions

- Estimation maximises the Gaussian log-likelihood with a multi-start Nelder-Mead search and BFGS polish under the reference constraints (omega positive, alpha nonnegative, gamma_j at least -alpha_j for j <= p and nonnegative afterwards, total persistence including half the gamma sum below one); standard errors come from the numerical Hessian.
- The recursion starts from the reference backcast: pre-sample squared errors and variances take the backcast value, and pre-sample asymmetry terms take half of it (the average of the positive and negative half).
- Compare its log-likelihood with `econ.ts.garch` on the same series to judge whether the asymmetry is real.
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

- Glosten, L. R., Jagannathan, R., & Runkle, D. E. (1993). On the relation between the expected value and the volatility of the nominal excess return on stocks. Journal of Finance, 48, 1801-1843. <https://doi.org/10.1111/j.1540-6261.1993.tb05128.x> Used for: The GJR asymmetry term for negative shocks.
- Bollerslev, T. (1986). Generalized autoregressive conditional heteroskedasticity. Journal of Econometrics, 31, 307-327. <https://doi.org/10.1016/0304-4076(86)90063-1> Used for: The GARCH model with lagged conditional variances.

## Verification

T2, compared with published values.

- arch GJR-GARCH(1,1,1) on 100\*diff-log realgdp (n=202): mu 0.87233896, omega 0.05637906, alpha1 0.1705032, gamma1 0.30347899, beta1 0.64910704, log-likelihood -243.18561828321032; see docs/literature/econ-ts.md
