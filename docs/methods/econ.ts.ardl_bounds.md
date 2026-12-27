# ARDL bounds test for cointegration

Method ID: `econ.ts.ardl_bounds`. Profiles: `neutral`, `spss`, `stata`.

The Pesaran-Shin-Smith bounds test on the unrestricted error-correction regression: the F statistic on the level terms against the I(0) lower and I(1) upper bounds.

## When to use it

Use it to test for a levels relationship between a dependent variable (`response`) and regressors (`variables`) without first classifying them as I(0) or I(1): the ARDL bounds test estimates an unrestricted error-correction model and compares the F statistic on the lagged levels with the Pesaran-Shin-Smith lower (I(0)) and upper (I(1)) bounds for the chosen case. `case` selects the deterministic specification (1: none; 2: restricted constant; 3: unrestricted constant; 4: unrestricted constant and trend with the trend restricted in the test; 5: unrestricted constant and trend, neither restricted). The lag orders come from `y_lags` (the differenced lags of the dependent variable) and `x_lags`, the comma-separated differenced lag counts of the regressors in order; each part left unset (`y_lags` 0, `x_lags` empty) is chosen by AIC over a grid (y lags 1 to 4, each x lag count 0 to 4) on a common sample.

## Assumptions

- The number of components in the bounds tables is the number of regressors plus one: the dependent variable counts as a component, which matters for looking up the critical values.
- The conclusion at the 95% bounds is `Cointegration` above the upper bound, `No cointegration` below the lower bound and `Inconclusive` between them; the p-values give the same statement on each bound's response surface.
- Orders are capped (y lags and each x lag count at most 4 in the automatic search); the common holdback sample uses the largest lag across the grid so the AIC values are comparable.
- The bounds assume no I(2) variable; that is the user's responsibility to check. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Case | `case` | whole number, 1 to 5 | `3` |
| y lags | `y_lags` | whole number, at least 0 | `0` |
| x lags (advanced) | `x_lags` | text | empty |

## Output

- `test`: one row per split group with the bounds F statistic, the p-values against the lower and upper bound surfaces, the sample size, the model and residual degrees of freedom, the lag orders used and the conclusion at 95%.
- `bounds`: the lower and upper critical values at the 90%, 95%, 99% and 99.9% levels.
- `coefficients`: the unrestricted error-correction regression with coefficients and standard errors.

## References

- Pesaran, M. H., Shin, Y., & Smith, R. J. (2001). Bounds testing approaches to the analysis of level relationships. Journal of Applied Econometrics, 16, 289-326. <https://doi.org/10.1002/jae.616> Used for: The ARDL bounds test for cointegration and its five cases.
- Kripfganz, S., & Schneider, D. C. (2020). Response surface regressions for critical value bounds and approximate p-values in equilibrium correction models. Oxford Bulletin of Economics and Statistics, 82, 1456-1481. <https://doi.org/10.1111/obes.12377> Used for: Approximate p-value response surfaces for the bounds test.

## Verification

T2, compared with published values.

- Stata bounds tests via the statsmodels BSD test suite on the dane data (UECM y lags 3, x orders 1/3/2 levels-inclusive): F case 1 = 0.7109023, case 2 = 5.116768, case 3 = 6.205875, case 4 = 5.430622, case 5 = 6.785325; case 3 critical values at 90/95/99/99.9%: 2.456553/3.516144, 2.877209/4.010500, 3.779853/5.050468, 4.985268/6.402243; see docs/literature/econ-ts.md
