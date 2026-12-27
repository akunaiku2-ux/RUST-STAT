# KPSS stationarity test

Method ID: `econ.ts.unitroot_kpss`. Profiles: `neutral`, `spss`, `stata`.

Tests the null hypothesis of stationarity around a mean or a trend with the KPSS Lagrange-multiplier statistic and a Bartlett long-run variance.

## When to use it

Use it to test the opposite null from the Dickey-Fuller tests: level or trend stationarity, with the alternative a random walk. Large values of the KPSS statistic argue against stationarity. `regression` chooses the null: `c` for level stationarity (the default) or `ct` for stationarity around a linear trend. `legacy` switches to the older lag rule (the Schwarz-criterion lag truncation used by the legacy implementation, 4 (n/100)^(1/4) rounded); by default the automatic lag count follows Hobijn, Franses and Ooms.

## Assumptions

- The statistic is the squared cumulative sum of the residuals of the detrended series, scaled by the long-run variance estimate at the chosen lag count with Bartlett weights.
- The p-value is interpolated on the tabulated points 10%, 5%, 2.5% and 1% and clipped to that range: reported 0.1 or 0.01 means the statistic fell outside the table, not an exact probability.
- The stationarity conclusion is the mirror image of the unit-root tests: reject when the statistic is large. Reading ADF and KPSS together separates unit-root, stationary and inconclusive cases.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministics | `regression` | `c`, `ct` | `c` |
| Lags | `lags` | whole number, at least 0 | `0` |
| Legacy lags (advanced) | `legacy` | `true` or `false` | `false` |

## Output

- `test`: one row per split group with the KPSS statistic, the interpolated p-value, the lag count, the number of observations and the 10%, 5%, 2.5% and 1% critical values.
- No coefficients table is reported; the detrending regression is part of the statistic, not an object of interest here.

## References

- Kwiatkowski, D., Phillips, P. C. B., Schmidt, P., & Shin, Y. (1992). Testing the null hypothesis of stationarity against the alternative of a unit root. Journal of Econometrics, 54, 159-178. <https://doi.org/10.1016/0304-4076(92)90104-Y> Used for: The stationarity LM statistic and its critical values.

## Verification

T2, compared with published values.

- statsmodels kpss on the sunspots series as printed in the stationarity notebook: regression c, automatic lags 0.669866 (p-value 0.016285, 7 lags); legacy lags 0.446646 (p-value 0.057049, 16 lags); on macrodata unemp 0.231990 (p-value 0.10, 9 lags); see docs/literature/econ-ts.md
