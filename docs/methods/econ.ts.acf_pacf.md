# Autocorrelation and partial autocorrelation

Method ID: `econ.ts.acf_pacf`. Profiles: `neutral`, `spss`, `stata`.

Computes the sample autocorrelation function (ACF) with Bartlett confidence intervals and the sample partial autocorrelation function (PACF) by the Yule-Walker or OLS method.

## When to use it

Use it to inspect the autocorrelation structure of a series: the sample autocorrelation function (ACF) at each lag and the sample partial autocorrelation function (PACF), which removes the effect of the shorter lags. `lags` sets the number of lags in both tables (0, the default, uses the reference defaults: min(int(10 log10 n), n - 1) for the ACF and min(int(10 log10 n), n/2 - 1) for the PACF); a requested count above n/2 is an error. `adjusted` divides the ACF autocovariances by n - k instead of n. `pacf_method` selects the PACF estimator: `ywadjusted` (the default, Yule-Walker on the adjusted autocovariances), `yw` (unadjusted), or `ols` (one regression per lag order). `alpha` sets the confidence level (default 0.05).

## Assumptions

- ACF intervals are Bartlett intervals: lag 0 is degenerate at 1, lag 1 has variance 1/n, and lag k >= 2 has variance (1/n)(1 + 2 sum of the squared ACF below k), so the bands widen quickly for persistent series - which is the point: slow decay signals nonstationarity or long memory.
- PACF intervals are the plain +/- z/sqrt(n) bands at every lag >= 1, the white-noise reference bands.
- The PACF cutoff order is the usual AR order diagnostic: significant partial autocorrelations up to order p and silence beyond suggest an AR(p).
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Lags | `lags` | whole number, at least 0 | `0` |
| Adjusted | `adjusted` | `true` or `false` | `false` |
| PACF method | `pacf_method` | `ywadjusted`, `yw`, `ols` | `ywadjusted` |
| Alpha | `alpha` | number | `0.05` |

## Output

- `acf`: one row per lag from 0 with the autocorrelation and its Bartlett confidence interval.
- `pacf`: one row per lag from 0 with the partial autocorrelation and its confidence interval.

## References

- Box, G. E. P., & Pierce, D. A. (1970). Distribution of residual autocorrelations in autoregressive-integrated moving average time series models. Journal of the American Statistical Association, 65, 1509-1526. <https://doi.org/10.1080/01621459.1970.10481180> Used for: The foundation of sample autocorrelations and Bartlett intervals.
- Quenouille, M. H. (1947). Notes on the estimation of periodicity. Biometrika, 34, 158-161. <https://doi.org/10.1093/biomet/34.1-2.158> Used for: Partial autocorrelations and the Levinson-Durbin recursion.

## Verification

T2, compared with published values.

- statsmodels acf/pacf on unemployment (n=203): acf lags 0..10 = 1, 0.95614769, 0.87964048, 0.79278695, 0.70633772, 0.62703196, 0.55577557, 0.49050306, 0.42883932, 0.37625982, 0.33159204 (adjusted lags 1..5 = 0.96088109, 0.88839312, 0.80467876, 0.72053546, 0.6428661); pacf ywadjusted lags 0..10 = 1, 0.96088109, -0.454966484, -0.00280073703, -0.000303139600, 0.0313136910, -0.0101684817, -0.0312559448, -0.0370196746, 0.0864484350, -0.0159151128; pacf ols lags 1..3 = 0.98804418, -0.67997394, 0.0680482; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-ts.md
