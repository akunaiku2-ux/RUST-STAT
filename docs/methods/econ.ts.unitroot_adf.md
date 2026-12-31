# Augmented Dickey-Fuller unit-root test

Method ID: `econ.ts.unitroot_adf`. Profiles: `neutral`, `spss`, `stata`.

Tests the unit-root hypothesis in the Augmented Dickey-Fuller regression with deterministic terms, differenced lags, and automatic lag-count selection.

## When to use it

Use it to test whether a series has a unit root, the usual first step before choosing between a levels and a differenced specification. Regress the change of the series on its lagged level, deterministic terms and lagged changes; the t ratio on the lagged level is the Augmented Dickey-Fuller statistic, and small values argue against a unit root in favour of (trend-)stationarity. The `regression` option picks the deterministic terms: none (`n`), a constant (`c`), a constant and trend (`ct`) or also a squared trend (`ctt`). `autolag` chooses the number of lagged differences automatically by AIC, BIC or the significance of the last lag, or fixes it (`none`); `max_lag` caps the search.

## Assumptions

- The regression is estimated on the common sample implied by the largest lag considered, so that the criteria for different lag counts are comparable; the reported sample size is that of the chosen regression.
- The p-value and critical values come from the MacKinnon (1996) response surface for the chosen deterministic terms and sample size; they are not the printed Dickey-Fuller tables.
- `n`, `c` and `ct` are the standard choices. `ctt` adds a squared trend and is rarely needed.
- A constant series cannot be tested and is reported as an error. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministics | `regression` | `n`, `c`, `ct`, `ctt` | `c` |
| Lag selection | `autolag` | `aic`, `bic`, `t-stat`, `none` | `aic` |
| Maximum lag | `max_lag` | whole number, at least 0 | `0` |

## Output

- `test`: one row per split group with the ADF t statistic, its MacKinnon p-value, the chosen lag count, the number of observations and the 1%, 5% and 10% critical values.
- `coefficients`: the chosen ADF regression with the coefficient, standard error and t statistic of every term.

## References

- Dickey, D. A., & Fuller, W. A. (1979). Distribution of the estimators for autoregressive time series with a unit root. Journal of the American Statistical Association, 74, 427-431. <https://doi.org/10.1080/01621459.1979.10482531> Used for: The unit-root test regression and the statistic's distribution.
- Said, S. E., & Dickey, D. A. (1984). Testing for unit roots in autoregressive-moving average models of unknown order. Biometrika, 71, 599-607. <https://doi.org/10.1093/biomet/71.3.599> Used for: The ADF regression with differenced lags for ARMA errors.
- MacKinnon, J. G. (1996). Numerical distribution functions for unit root and cointegration tests. Journal of Applied Econometrics, 11, 601-618. Used for: Numerical distribution functions and p-value response surfaces.

## Verification

T2, compared with published values.

- statsmodels adfuller on the sunspots series as printed in the stationarity notebook: statistic -2.837781, p-value 0.053076, 8 lags, 300 observations, critical values -3.452337/-2.871223/-2.571929; on macrodata unemp: -2.53646, p-value 0.10685, 9 lags, 193 observations; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-ts.md
