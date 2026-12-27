# Jarque-Bera normality test

Method ID: `econ.diag.jarque_bera`. Profiles: `neutral`, `spss`, `stata`.

Tests normality of the regression residuals by their skewness and kurtosis against the normal values.

## When to use it

Use it to check whether the residuals of the regression of the `response` on a constant and the `variables` look normal: with sample skewness S and kurtosis K (divisors n), JB = n (S^2 + (K-3)^2/4) is compared with chi-square(2). With no `variables` the tested series is the response less its mean. Skewness and kurtosis are reported alongside so the direction of any departure is visible.

## Assumptions

- The reference implementation tests the given series as supplied; here the tested series is the regression residual (or the demeaned response when no regressors are given). No degrees-of-freedom adjustment is made for estimated regression coefficients.
- A constant residual series is an error.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 0 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `test`: one row per split group with the JB statistic, its p-value, the residual skewness and kurtosis and the sample size.

## References

- Jarque, C. M., & Bera, A. K. (1980). Efficient tests for normality, homoscedasticity and serial independence of regression residuals. Economics Letters, 6, 255-259. <https://doi.org/10.1016/0165-1765(80)90024-5> Used for: The skewness-kurtosis normality statistic on residuals.
- Jarque, C. M., & Bera, A. K. (1987). A test for normality of observations and regression residuals. International Statistical Review, 55, 163. <https://doi.org/10.2307/1403192> Used for: The asymptotic chi-square(2) calibration.

## Verification

T2, compared with published values.

- statsmodels jarque_bera on the diff-log macrodata residuals: JB 43.3512726043 p 3.8582535303e-10, skewness 0.4725661442, kurtosis 5.0633398187; see docs/literature/econ-diag.md
