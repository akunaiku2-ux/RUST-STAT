# Engle-Granger cointegration test

Method ID: `econ.ts.coint_engle_granger`. Profiles: `neutral`, `spss`, `stata`.

The Engle-Granger two-step cointegration test: OLS of the response on its regressors, then an ADF test without deterministics on the residuals with MacKinnon critical values.

## When to use it

Use it for the two-step Engle-Granger cointegration test: regress the `response` on the `variables` (and deterministic terms per `trend`: `c` the default, `ct`, `t`, `ctt` or `n`), then run an Augmented Dickey-Fuller test without deterministic terms on the residuals. The residual-based statistic is compared with the MacKinnon critical values for a cointegrating regression with one more variable than the number of estimated cointegrating coefficients would suggest, which the `test` table reports. The lag count of the second stage follows the ADF rule of the chosen `autolag` (AIC by default) up to `max_lag`.

## Assumptions

- The number of variables in the MacKinnon surface is the number of regressors plus one (the estimated cointegrating relation itself), evaluated at the residual-regression sample size; for `n` there are no cointegration critical values and they are undefined.
- If the first stage fits perfectly, the residuals are zero and the test is undefined; the first-stage coefficients are still reported and the statistic carries its reason.
- The test is a single-equation procedure: with several cointegrating relations it can miss them, where `econ.ts.coint_johansen` is the system method.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministics | `trend` | `c`, `ct`, `ctt`, `n` | `c` |
| Lag selection | `autolag` | `aic`, `bic`, `t-stat`, `none` | `aic` |
| Maximum lag | `max_lag` | whole number, at least 0 | `0` |

## Output

- `test`: one row per split group with the ADF statistic on the residuals, its MacKinnon p-value, the lag count, the number of observations and the 1%, 5% and 10% critical values for cointegration.
- `coefficients`: the first-stage cointegrating regression with coefficients and standard errors.

## References

- Engle, R. F., & Granger, C. W. J. (1987). Co-integration and error correction: representation, estimation, and testing. Econometrica, 55, 251-276. <https://doi.org/10.2307/1913236> Used for: The Engle-Granger two-step cointegration test.
- MacKinnon, J. G. (1996). Numerical distribution functions for unit root and cointegration tests. Journal of Applied Econometrics, 11, 601-618. Used for: Critical values for residual-based cointegration tests.

## Verification

T2, compared with published values.

- Stata egranger critical values via the statsmodels BSD test suite (T=200): trend ct, one regressor -4.406102369132/-3.82866685109/-3.532082997903; trend c, one regressor -3.952321293401682/-3.367006313729/-3.065831247948; on macrodata realcons on realgdp (trend c, AIC): statistic -1.830171, p-value 0.614955; see docs/literature/econ-ts.md
