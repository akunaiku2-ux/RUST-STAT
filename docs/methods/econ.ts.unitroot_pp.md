# Phillips-Perron unit-root test

Method ID: `econ.ts.unitroot_pp`. Profiles: `neutral`, `spss`, `stata`.

Tests the unit-root hypothesis with the Phillips-Perron nonparametric correction for autocorrelated errors: the Z(t) and Z(alpha) statistics from the levels regression.

## When to use it

Use it as a nonparametric alternative to the Augmented Dickey-Fuller test: the same levels regression, but the unit-root statistics Z(t) and Z(alpha) are corrected for autocorrelated and heteroskedastic errors with a Newey-West long-run variance instead of adding lagged differences. `trend` selects the deterministic terms (`n`, `c`, `ct`, default `ct`), `lags` fixes the bandwidth of the long-run variance (0, the default, chooses it by the Newey-West rule of thumb), and `test_type` picks which statistic is primary: Z(t) (`tau`, default) or Z(alpha) (`rho`). Both statistics are always reported.

## Assumptions

- The long-run variance uses the Bartlett kernel on the regression residuals, demeaned only through the regression itself; with lags 0 the bandwidth is ceil(12 (n/100)^(1/4)) on the full series length.
- For `c` and `ct` the statistic is computed on the mean-centred series, as in the reference implementation; the reported regression is on the series as given.
- The p-values and critical values come from the MacKinnon response surfaces for the Phillips-Perron distributions, evaluated at the regression sample size.
- A constant series cannot be tested and is reported as an error. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministics | `trend` | `n`, `c`, `ct` | `ct` |
| Primary statistic | `test_type` | `tau`, `rho` | `tau` |
| Lags | `lags` | whole number, at least 0 | `0` |

## Output

- `test`: one row per split group with the primary statistic (`statistic`) and its p-value, both Z(t) (`statistic_tau`) and Z(alpha) (`statistic_rho`), the bandwidth, the number of observations and the 1%, 5% and 10% critical values of the primary statistic.
- `coefficients`: the levels regression behind the statistics, with coefficients and standard errors.

## References

- Phillips, P. C. B., & Perron, P. (1988). Testing for a unit root in time series regression. Biometrika, 75, 335-346. <https://doi.org/10.1093/biomet/75.2.335> Used for: The nonparametric Z(t) and Z(alpha) corrections for autocorrelated errors.
- MacKinnon, J. G. (1996). Numerical distribution functions for unit root and cointegration tests. Journal of Applied Econometrics, 11, 601-618. Used for: Numerical distribution functions and p-value response surfaces.

## Verification

T2, compared with published values.

- arch PhillipsPerron printed fixture on diff-log macrodata cpi (202 observations), trend c and 12 lags: Z(t) -7.8076799, Z(alpha) -108.1560572; automatic lags (15): Z(t) -8.13557848; trend ct automatic: Z(t) -8.20215821, Z(alpha) -120.32706602; see docs/literature/econ-ts.md
