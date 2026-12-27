# Zivot-Andrews unit-root test with a structural break

Method ID: `econ.ts.unitroot_zivot_andrews`. Profiles: `neutral`, `spss`, `stata`.

Tests the unit-root hypothesis against a stationary alternative with one structural break whose location is searched from the data (model A: level break, B: trend break, C: both).

## When to use it

Use it to test a unit root when the series may instead be stationary around a broken trend: the break date is unknown and estimated from the data, which the plain Dickey-Fuller tests misread as a unit root. Model A (`a`) allows a level shift, model B (`b`) a trend shift and model C (`c`) both. `method` chooses the lag count: `fixed`, `t-stat` (the lag by sequential significance testing), `aic` or `bic`; with a selection method the maximum tried is `max_lags` (an automatic rule of thumb when 0). `trim` (default 0.15) keeps the break search in the interior of the sample, and `lags` fixes the lag count under `fixed`.

## Assumptions

- The reported statistic is the minimum, over all admissible break dates, of the t ratio on the lagged level in the break regression. Because the break date is estimated, the critical values are more negative than the Dickey-Fuller ones and depend on the model.
- The p-value is interpolated from the published Zivot-Andrews quantile tables for the model; outside the tabulated range it is clipped, so a reported 0.001 or 1 is a bound, not an exact probability.
- With a lag-selection method the lag count is settled before the break search, on the trend-stationary regression with constant and trend.
- The break index is 1-based. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Break model | `model` | `a`, `b`, `c` | `a` |
| Lag selection | `method` | `fixed`, `t-stat`, `aic`, `bic` | `t-stat` |
| Lags | `lags` | whole number, at least 0 | `1` |
| Maximum lag | `max_lags` | whole number, at least 0 | `0` |
| Trim proportion | `trim` | number, 0 to 0.5 | `0.15` |

## Output

- `test`: one row per split group with the minimum t statistic, its interpolated p-value, the lag count used, the number of observations, the estimated break index and the 1%, 5% and 10% critical values.

## References

- Zivot, E., & Andrews, D. W. K. (1992). Further evidence on the great crash, the oil-price shock, and the unit-root hypothesis. Journal of Business & Economic Statistics, 10, 251-270. <https://doi.org/10.1080/07350015.1992.10509904> Used for: The unit-root test with one endogenous structural break.

## Verification

T2, compared with published values.

- arch ZivotAndrews on the urca fixture series as printed: REAL\_GNP (model a, 8 lags) -5.57615, p-value 0.00312; GNP\_DEFLATOR (model a, t-stat search to 8 lags) -4.12155 at 5 lags, p-value 0.28024; STOCK\_PRICES (model c, t-stat search to 8) -5.60689 at 1 lag, p-value 0.00894; REAL\_GNP\_QTR (model b, t-stat search to 12) -3.02761, p-value 0.63993; see docs/literature/econ-ts.md
