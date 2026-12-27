# ARIMA model by exact maximum likelihood

Method ID: `econ.ts.arima`. Profiles: `neutral`, `spss`, `stata`.

Estimates a seasonal ARIMA model with the exact Gaussian likelihood from the exact diffuse Kalman filter, including standard errors from the numerical Hessian.

## When to use it

Use it to fit a seasonal ARIMA model by exact Gaussian maximum likelihood: the model is written as a state space and the exact diffuse Kalman filter supplies the likelihood, so differencing, seasonal differencing and diffuse starting values need no approximation. `p`, `d`, `q` are the usual orders and `seasonal_p`, `seasonal_d`, `seasonal_q` with `seasonal_period` the seasonal ones. `trend` selects the deterministic terms of the differenced model; `auto` (the default for this method) chooses a constant exactly when the model is not differenced in any way, the convention of the reference implementation. Standard errors come from the numerical Hessian of the negative log-likelihood at the optimum.

## Assumptions

- The optimisation runs Nelder-Mead, then BFGS, then a restarted Nelder-Mead from the best point found, starting from a white-noise model; a failed polish never replaces a better point.
- Because the diffuse likelihood is exact, models with different differencing can still only be compared on their own terms: the reported nobs is the series length and the likelihoods of differently differenced models are not comparable.
- The constant of a differenced model is a drift; it is included in the terms of the differenced equation.
- Roots outside the stationarity region are not excluded by constraint; check the estimates. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| p | `p` | whole number, at least 0 | `0` |
| d | `d` | whole number, at least 0 | `0` |
| q | `q` | whole number, at least 0 | `0` |
| Seasonal P | `seasonal_p` | whole number, at least 0 | `0` |
| Seasonal D | `seasonal_d` | whole number, at least 0 | `0` |
| Seasonal Q | `seasonal_q` | whole number, at least 0 | `0` |
| Seasonal period | `seasonal_period` | whole number, at least 0 | `0` |
| Deterministics | `trend` | `auto`, `c`, `ct`, `t`, `ctt`, `n` | `auto` |

## Output

- `coefficients`: one row per parameter (ar, ma, sar, sma, deterministic terms, sigma2) with the estimate, its standard error, z statistic and p-value.
- `fit`: one row with the log-likelihood, AIC, BIC, HQIC, sigma2, the number of observations and the number of parameters.

## References

- Box, G. E. P., Jenkins, G. M., & Reinsel, G. C. (2008). Time series analysis: forecasting and control (4th ed.). Wiley. Used for: The ARIMA model and the multiplicative seasonal form.
- Durbin, J., & Koopman, S. J. (2012). Time series analysis by state space methods (2nd ed.). Oxford University Press. <https://doi.org/10.1093/acprof:oso/9780199641178.001.0001> Used for: The state-space form and the exact diffuse likelihood.

## Verification

T2, compared with published values.

- statsmodels SARIMAX (BSD) on the WPI series (124 observations), ARIMA(1,1,1) with constant: intercept 0.094303, ar1 0.874227, ma1 -0.412045, sigma2 0.525684, log-likelihood -135.351314, AIC 278.702628, BIC 289.951365; on the airline series, ARIMA(0,1,1)(0,1,1)\[12\]: ma1 -0.308677, sma1 -0.107449, sigma2 135.42, log-likelihood -507.501484; see docs/literature/econ-ts.md
