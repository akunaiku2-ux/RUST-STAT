# Durbin-Watson statistic

Method ID: `econ.diag.durbin_watson`. Profiles: `neutral`, `spss`, `stata`.

The Durbin-Watson ratio of squared successive residual differences to squared residuals, near 2 without first-order autocorrelation.

## When to use it

Use it as a quick first-order serial-correlation check on the residuals of the regression of the `response` on a constant and the `variables`: d = sum (e_t - e_{t-1})^2 / sum e_t^2 lies between 0 and 4, near 2 under no first-order autocorrelation, toward 0 under positive and toward 4 under negative autocorrelation. No p-value is reported, because the exact null distribution depends on the design matrix; for a formal test at higher lags use the Breusch-Godfrey test.

## Assumptions

- The statistic is invalid (biased toward 2) when lagged responses are regressors; the Breusch-Godfrey test does not have that limitation.
- A constant residual series is an error.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 0 to 32 | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `test`: one row per split group with the Durbin-Watson statistic and the sample size.

## References

- Durbin, J., & Watson, G. S. (1950). Testing for serial correlation in least squares regression. I. Biometrika, 37, 409-428. <https://doi.org/10.1093/biomet/37.3-4.409> Used for: The Durbin-Watson statistic and its interpretation.

## Verification

T2, compared with published values.

- statsmodels durbin\_watson on diff-log macrodata residuals: 1.9346813624; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-diag.md
