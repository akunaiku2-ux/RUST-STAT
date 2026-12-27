# SARIMAX model by exact maximum likelihood

Method ID: `econ.ts.sarimax`. Profiles: `neutral`, `spss`, `stata`.

Estimates a seasonal ARIMA model with exogenous (level) regressors through the exact Gaussian likelihood of the exact diffuse Kalman filter.

## When to use it

Use it to fit a seasonal ARIMA model with exogenous regressors by exact Gaussian maximum likelihood, as in `econ.ts.arima` but with the level regressors of the optional `exog` slot added to the equation (they are not differenced, following the reference implementation). `trend` defaults to a constant here rather than the automatic rule. The `exog` slot is optional: omitted, the method is the plain ARIMA model with a constant.

## Assumptions

- The regressors enter in levels and shift the mean of the (differenced) dependent variable; their coefficients are estimated jointly with the ARIMA parameters by the same exact diffuse filter.
- The optimisation and standard errors are as in `econ.ts.arima`: Nelder-Mead, BFGS, restarted Nelder-Mead, Hessian standard errors.
- BIC uses the effective sample size after the exact-diffuse start-up, as in the reference implementation.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Exogenous | `exog` | 1 or more, optional | any | number, whole number, true or false |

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
| Deterministics | `trend` | `c`, `ct`, `t`, `ctt`, `n` | `c` |

## Output

- `coefficients`: one row per parameter (ar, ma, sar, sma, deterministic terms, the exog coefficients under their variable names, sigma2) with the estimate, standard error, z statistic and p-value.
- `fit`: one row with the log-likelihood, AIC, BIC, HQIC, sigma2, the number of observations and the number of parameters.

## References

- Box, G. E. P., Jenkins, G. M., & Reinsel, G. C. (2008). Time series analysis: forecasting and control (4th ed.). Wiley. Used for: The ARIMA model and the multiplicative seasonal form.
- Durbin, J., & Koopman, S. J. (2012). Time series analysis by state space methods (2nd ed.). Oxford University Press. <https://doi.org/10.1093/acprof:oso/9780199641178.001.0001> Used for: The state-space form and the exact diffuse likelihood.

## Verification

T2, compared with published values.

- statsmodels SARIMAX (BSD) exact-ML printed values: airline ARIMA(0,1,1)(0,1,1)\[12\] ma1 -0.308677, sma1 -0.107449, sigma2 135.42, log-likelihood -507.501484; WPI ARIMA(1,1,1) as in econ.ts.arima; see docs/literature/econ-ts.md
