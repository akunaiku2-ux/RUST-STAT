# Ljung-Box and Box-Pierce portmanteau tests

Method ID: `econ.diag.ljung_box`. Profiles: `neutral`, `spss`, `stata`.

Portmanteau tests of residual autocorrelation at every lag up to the chosen maximum, with the model degrees of freedom deducted.

## When to use it

Use it to test jointly whether the first h residual autocorrelations are all zero, for every h up to `nlags` (0, the default, uses min(10, n div 5)). The Ljung-Box statistic n (n+2) sum rho_j^2/(n-j) and the Box-Pierce statistic n sum rho_j^2 are each compared with chi-square(h - `model_df`); `model_df` deducts the degrees of freedom consumed by an estimated ARMA-type model, and p-values are undefined while h does not exceed it. Residuals come from the regression of the `response` on a constant and the `variables`.

## Assumptions

- Autocorrelations use divisor n on the demeaned residuals, as in the reference implementation.
- The chi-square calibration is asymptotic and does not account for the regression estimation beyond the `model_df` deduction.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 0 to 32 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Maximum lag | `nlags` | whole number, at least 0 | `0` |
| Model degrees of freedom | `model_df` | whole number, at least 0 | `0` |

## Output

- `test`: one row per lag h with the Ljung-Box and Box-Pierce statistics, their p-values, the degrees of freedom used and the sample size.

## References

- Ljung, G. M., & Box, G. E. P. (1978). On a measure of lack of fit in time series models. Biometrika, 65, 297-303. <https://doi.org/10.1093/biomet/65.2.297> Used for: The weighted Ljung-Box portmanteau statistic.

## Verification

T2, compared with published values.

- statsmodels acorr\_ljungbox on diff-log macrodata residuals: h=20 LB 26.851740 p 0.139487, BP 25.368059; h=4 LB 8.331701 p 0.080156; model\_df 2 h=10 p 0.072326; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-diag.md
