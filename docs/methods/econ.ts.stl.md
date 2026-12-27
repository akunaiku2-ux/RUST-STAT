# Seasonal-trend decomposition by LOESS (STL)

Method ID: `econ.ts.stl`. Profiles: `neutral`, `spss`, `stata`.

Splits a periodic series into seasonal, trend and remainder components with iterated loess smoothing (Cleveland et al.), robust to outliers on request.

## When to use it

Use it to decompose a periodic series into seasonal, trend and remainder components by repeated loess smoothing (STL), robustly if `robust` is true. `period` is required and states the seasonal period (12 for monthly data). The windows can be set explicitly: `seasonal` (default 7), `trend` and `low_pass` (0, the default, applies the Cleveland rule: the trend window from the seasonal window and the period, the low-pass window the smallest odd number above the period), the degrees `seasonal_deg`, `trend_deg` and `low_pass_deg` (0 or 1, all default 1), and `inner_iter` / `outer_iter` for the loess loops (0 applies the defaults: 2 and 15 when robust, 5 and 0 otherwise).

## Assumptions

- All explicit windows must be odd and at least 3; the trend and low-pass windows must exceed the period. The series must be longer than its period.
- The defaults reproduce the reference implementation numerically: the seasonal smoothing uses the sliding loess step with the seasonal window, and the trend uses the low-pass filter composed of moving averages.
- With `robust`, an outer robustness loop downweights outlier observations; the remainder then moves towards the fitted curve at outlying points.
- The three components add up to the observed value at every point. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Period | `period` | whole number, at least 0 | `0` |
| Seasonal window | `seasonal` | whole number, at least 0 | `7` |
| Trend window | `trend` | whole number, at least 0 | `0` |
| Low-pass window | `low_pass` | whole number, at least 0 | `0` |
| Seasonal degree | `seasonal_deg` | whole number, 0 to 1 | `1` |
| Trend degree | `trend_deg` | whole number, 0 to 1 | `1` |
| Low-pass degree | `low_pass_deg` | whole number, 0 to 1 | `1` |
| Robust | `robust` | `true` or `false` | `false` |
| Inner iterations (advanced) | `inner_iter` | whole number, at least 0 | `0` |
| Outer iterations (advanced) | `outer_iter` | whole number, at least 0 | `0` |

## Output

- `components`: one row per observation with the index, the observed value, the seasonal component, the trend and the remainder.

## References

- Cleveland, R. B., Cleveland, W. S., McRae, J. E., & Terpenning, I. (1990). STL: a seasonal-trend decomposition procedure based on loess. Journal of Business & Economic Statistics, 8, 235-282. Used for: The STL seasonal-trend decomposition with iterated loess smoothing.

## Verification

T2, compared with published values.

- statsmodels STL (BSD) on the fixture series y\_t = 10 + 0.3t + 5 sin(2 pi t/12) + eps\_t, eps from RandomState(42), period 12, defaults: resid first values -0.164147, 0.056077, 0.120829, 0.119899; robust resid -0.012105, 0.011215, 0.016395, 0.019587; see docs/literature/econ-ts.md
