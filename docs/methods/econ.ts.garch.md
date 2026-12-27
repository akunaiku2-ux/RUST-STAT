# GARCH model

Method ID: `econ.ts.garch`. Profiles: `neutral`, `spss`, `stata`.

Estimates a GARCH(p,q) model by Gaussian maximum likelihood: the conditional variance follows ω + Σ αᵢ ε²ᵢ + Σ βⱼ σ²ⱼ of the mean-model errors.

## When to use it

Use it to model a series whose variance clusters over time: a GARCH(p,q) model (defaults p = q = 1) writes the conditional variance as a constant plus weighted past squared errors (the ARCH terms) and past conditional variances (the GARCH terms). It is estimated by Gaussian maximum likelihood over the residuals of the mean equation, which is a constant (`mean` = `constant`, the default) or zero (`mean` = `zero`). Use it for financial-return-like series where large moves follow large moves; the sum of the ARCH and GARCH coefficients measures persistence.

## Assumptions

- Estimation maximises the Gaussian log-likelihood over all observations with a multi-start Nelder-Mead search and a BFGS polish on a constraint-penalised objective (omega positive, ARCH and GARCH coefficients nonnegative, total persistence below one); standard errors come from the numerical Hessian of the unpenalised log-likelihood.
- The recursion is started from the reference backcast: a 0.94-weighted mean of the first squared initial residuals, held fixed during estimation, so the first conditional variance is the backcast itself.
- Check estimated persistence: values near or above one mean shocks to the variance barely decay and the unconditional variance is barely defined.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| p | `p` | whole number, at least 0 | `1` |
| q | `q` | whole number, at least 0 | `1` |
| Mean | `mean` | `constant`, `zero` | `constant` |

## Output

- `coefficients`: one row per parameter (`const` for the mean, `omega`, `alpha1`..., `beta1`...) with the estimate, standard error, z and p-value.
- `fit`: one row with the log-likelihood, AIC, BIC, the number of observations and parameters.
- `variance`: one row per observation with the fitted conditional variance.

## References

- Engle, R. F. (1982). Autoregressive conditional heteroscedasticity with estimates of the variance of United Kingdom inflation. Econometrica, 50, 987-1007. <https://doi.org/10.2307/1912773> Used for: The conditional-heteroskedasticity foundation.
- Bollerslev, T. (1986). Generalized autoregressive conditional heteroskedasticity. Journal of Econometrics, 31, 307-327. <https://doi.org/10.1016/0304-4076(86)90063-1> Used for: The GARCH model with lagged conditional variances.

## Verification

T2, compared with published values.

- arch GARCH(1,1) on 100\*diff-log realgdp (n=202): mu 0.85174873, omega 0.03322788, alpha1 0.23643621, beta1 0.74852538, log-likelihood -244.59051100550636; see docs/literature/econ-ts.md
