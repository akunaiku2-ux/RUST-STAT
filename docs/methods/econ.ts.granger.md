# Granger causality test

Method ID: `econ.ts.granger`. Profiles: `neutral`, `spss`, `stata`.

Tests for each lag 1..max\_lag whether the lags of the cause variables help predict the response beyond its own lags; F, chi-squared and LR statistics.

## When to use it

Use it to ask whether lagged values of the `variables` help predict the `response` beyond the response's own lags, at each lag order from 1 to `max_lag` (default 4): the regression of the response on deterministic terms (`trend`, default a constant `c`) and its own lags is compared with the regression that also includes the lags of every cause variable. Three equivalent statistics are reported per order: the SSR F statistic, the SSR chi-square T(RSS_r - RSS_u)/RSS_u, and the Gaussian likelihood-ratio statistic, each with its p-value. Small p-values say the cause variables Granger-cause the response at that lag order.

## Assumptions

- Each lag order uses its own maximal sample (the first p observations are lost), as in the reference implementation; the reported nobs is that order's sample size.
- The four candidate causes are unrestricted together: with several variables the null is that none of them Granger-causes the response. df_num is p times the number of cause variables.
- A perfect unrestricted fit (zero residual sum of squares) makes the tests undefined and is an error, as in the reference implementation.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Causes | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Maximum lag | `max_lag` | whole number, 1 to 20 | `4` |
| Deterministics | `trend` | `n`, `c`, `ct`, `ctt` | `c` |

## Output

- `test`: one row per lag order with the F, chi-square and likelihood-ratio statistics, their p-values, the estimation sample size and the residual degrees of freedom.

## References

- Granger, C. W. J. (1969). Investigating causal relations by econometric models and cross-spectral methods. Econometrica, 37, 424-438. <https://doi.org/10.2307/1912791> Used for: The Granger causality test between series.

## Verification

T2, compared with published values.

- statsmodels grangercausalitytests on diff-log realgdp \<- diff-log realcons (n=202): lag 1 F 28.9969709 p 2e-7, chi2 29.4363189, LR 27.4705981, df\_resid 198; lag 2 F 19.0353176; lag 3 F 13.5290023; lag 4 F 11.0070212; see docs/literature/econ-ts.md
