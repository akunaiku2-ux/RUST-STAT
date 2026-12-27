# Johansen cointegration test

Method ID: `econ.ts.coint_johansen`. Profiles: `neutral`, `spss`, `stata`.

The Johansen cointegration-rank test: trace and maximum-eigenvalue statistics from the error-correction form of the VAR, with MacKinnon-Haug-Michelis critical values.

## When to use it

Use it to test for cointegration among the `variables` as a system: the Johansen trace and maximum-eigenvalue statistics from the canonical correlations of the differenced series and the lagged levels, after partialling out deterministic terms and lagged differences. `det_order` selects the deterministic specification (-1: no deterministics in the differences; 0: a constant in the differences, the default; 1: a constant and trend in the differences), and `k_ar_diff` the number of lagged differences (default 1). The rows of the `test` table correspond to testing at most r cointegrating relations for r = 0, 1, ..., with the MacKinnon-Haug-Michelis critical values.

## Assumptions

- The deterministic terms are partialled out by the levels-detrend algorithm of the reference implementation (regressing the levels on the polynomial in scaled time, differencing, and demeaning when the order requires it), not by simply adding them to the differences; the values therefore match the reference implementation to its printed digits.
- The eigenvalues are the squared canonical correlations, sorted decreasingly; the trace statistic accumulates -T log(1 - lambda) from the smallest, the maximum-eigenvalue statistic uses a single term.
- The critical-value tables cover at most 12 variables; beyond that the statistics are reported and the critical values are undefined with their reason.
- All variables should be of the same order of integration, normally I(1) levels. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministic order | `det_order` | whole number, -1 to 1 | `0` |
| AR difference lags | `k_ar_diff` | whole number, at least 0 | `1` |

## Output

- `test`: one row per tested rank r with the r-th eigenvalue, the trace and maximum-eigenvalue statistics, their 90%, 95% and 99% critical values, and the number of observations.

## References

- Johansen, S. (1988). Statistical analysis of cointegration vectors. Journal of Economic Dynamics and Control, 12, 231-254. <https://doi.org/10.1016/0165-1889(88)90041-3> Used for: The trace and maximum-eigenvalue likelihood-ratio statistics.
- Johansen, S. (1991). Estimation and hypothesis testing of cointegration vectors in Gaussian vector autoregressive models. Econometrica, 59, 1551-1580. <https://doi.org/10.2307/2938278> Used for: Cointegration-vector estimation in Gaussian VAR models.
- MacKinnon, J. G., Haug, A. A., & Michelis, L. (1999). Numerical distribution functions of likelihood ratio tests for cointegration. Journal of Applied Econometrics, 14, 563-577. Used for: The Johansen critical-value tables.

## Verification

T2, compared with published values.

- statsmodels coint\_johansen on log macrodata levels (realgdp, realcons, realinv), k\_ar\_diff 1: det\_order -1 trace 110.033/12.304/0.055, max-eig 97.728/12.250/0.055; det\_order 0 trace 28.868/11.444/2.591; det\_order 1 trace 26.991/9.229/2.557; see docs/literature/econ-ts.md
