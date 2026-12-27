# Engle ARCH LM test

Method ID: `econ.diag.arch_lm`. Profiles: `neutral`, `spss`, `stata`.

Lagrange-multiplier test for autoregressive conditional heteroskedasticity, from the auxiliary regression of squared residuals on their lags.

## When to use it

Use it to test whether the residual variance is predictable from its own past, the defining feature of ARCH/GARCH errors. The squared residuals of the regression of the `response` on a constant and the `variables` are regressed on a constant and their first `nlags` lags; LM = (n - nlags - `ddof`) R^2 is compared with chi-square(`nlags`), with the equivalent F statistic alongside. `nlags` 0 (the default) uses min(10, n div 5). `ddof` deducts further degrees of freedom from the LM factor when the residuals come from a fitted model with that many estimated parameters.

## Assumptions

- The auxiliary regression runs over rows nlags+1..n; the reported nobs is the auxiliary sample size.
- `ddof` only rescales the LM statistic; the F statistic and its p-value are the plain auxiliary-regression values, as in the reference implementation.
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
| Degrees-of-freedom correction | `ddof` | whole number, at least 0 | `0` |

## Output

- `test`: one row per split group with the LM statistic and p-value, the F statistic and p-value, the lag count, the ddof used and the auxiliary sample size.

## References

- Engle, R. F. (1982). Autoregressive conditional heteroscedasticity with estimates of the variance of United Kingdom inflation. Econometrica, 50, 987. <https://doi.org/10.2307/1912773> Used for: The ARCH Lagrange-multiplier test on squared residuals.

## Verification

T2, compared with published values.

- statsmodels het_arch on the diff-log macrodata residuals: nlags 4, ddof 0: LM 8.3919086549 p 0.0782321947, F 2.1355079824 p 0.0779318859; ddof 3: LM 8.2647585238; see docs/literature/econ-diag.md
