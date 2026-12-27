# Hodrick-Prescott filter

Method ID: `econ.ts.filter_hp`. Profiles: `neutral`, `spss`, `stata`.

Splits a series into a smooth trend and a cyclical component with the Hodrick-Prescott penalty on second differences of the trend.

## When to use it

Use it to split a series into a smooth trend and the cycle around it, the Hodrick-Prescott filter: the trend minimises the sum of squared deviations from the series plus `lambda` times the sum of squared second differences of the trend. The default 1600 is the conventional value for quarterly data; smaller values (for example 6.25 monthly, 100 annual in the usual calibration) give a more flexible trend. With `lambda` 0 the trend is the series itself and the cycle is zero. The filter is computed within each split group separately.

## Assumptions

- The estimate solves (I + lambda K'K) tau = y for the second-difference matrix K, which is exact but dense: series longer than 4096 observations are rejected rather than computed slowly.
- The filter is two-sided and symmetric: the trend at the ends of the sample is less reliable, a well-known weakness of the Hodrick-Prescott filter.
- The cycle is the series minus the trend, observation by observation.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Lambda | `lambda` | number, at least 0 | `1600.0` |

## Output

- `components`: one row per observation with the index, the observed value, the trend and the cycle.

## References

- Hodrick, R. J., & Prescott, E. C. (1997). Postwar U.S. business cycles: an empirical investigation. Journal of Money, Credit and Banking, 29, 1-24. <https://doi.org/10.2307/2953682> Used for: The trend-cycle filter penalising second differences of the trend.

## Verification

T2, compared with published values.

- Stata hpfilter expected array for macrodata realgdp (203 observations, lambda 1600) as embedded in the statsmodels BSD test suite: first cycle/trend rows (39.5119148, 2670.837085), (80.0885325, 2698.712468), (48.8754551, 2726.612545); last rows (-349.0478058, 13274.45771), (-397.5570729, 13299.06107), (-333.1152428, 13323.45428); see docs/literature/econ-ts.md
