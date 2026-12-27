# Breusch-Godfrey serial-correlation LM test

Method ID: `econ.diag.breusch_godfrey`. Profiles: `neutral`, `spss`, `stata`.

Lagrange-multiplier test for residual autocorrelation up to a chosen lag order, from the auxiliary regression of the residuals on the design and their own lags.

## When to use it

Use it after fitting a regression of the `response` on a constant and the `variables` to test whether the residuals are serially correlated up to lag `nlags`. The residuals are regressed on the original design and their own first `nlags` lags over the last n - nlags observations; LM = (n - nlags) R^2 is compared with chi-square(`nlags`), and the equivalent F statistic on the lag coefficients is reported as well. `nlags` 0 (the default) uses min(10, n div 5). Unlike the Durbin-Watson statistic it stays valid when lagged responses are among the regressors.

## Assumptions

- The auxiliary regression is estimated over rows nlags+1..n, so the reported nobs is smaller than the regression sample by the lag count.
- The design must have strictly fewer columns than the auxiliary sample minus the lag block, otherwise the test is an error.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 0 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of lags | `nlags` | whole number, at least 0 | `0` |

## Output

- `test`: one row per split group with the LM statistic and p-value, the F statistic and p-value, the lag count used and the auxiliary sample size.

## References

- Breusch, T. S. (1978). Testing for autocorrelation in dynamic linear models. Australian Economic Papers, 17, 334-355. <https://doi.org/10.1111/j.1467-8454.1978.tb00635.x> Used for: The LM test for serial correlation, including with lagged dependent variables.
- Godfrey, L. G. (1978). Testing against general autoregressive and moving average error models when the regressors include lagged dependent variables. Econometrica, 46, 1293. <https://doi.org/10.2307/1913829> Used for: The auxiliary-regression form of the test.

## Verification

T2, compared with published values.

- statsmodels acorr_breusch_godfrey on the diff-log macrodata regression (DL realgdp on DL realcons, DL realinv, n=202): nlags 4 LM 8.1936716144 p 0.0847359024, F 2.0610343044 p 0.0874276756; nlags 2 LM 0.7462358641; see docs/literature/econ-diag.md
